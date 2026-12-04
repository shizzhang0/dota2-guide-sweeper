pub mod cache;
pub mod guide;
pub mod i18n;
pub mod protocol;
mod steam;
mod steam_dll;
pub mod worker;
mod worker_client;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use cache::CacheFile;
use protocol::{Account, AppError, Event, ItemResult, Request, Stage};

/// 同一时间只允许一个 Steam 操作
#[derive(Default)]
struct WorkerBusy(AtomicBool);

/// 占用期间持有；不管从哪条路径返回都会释放
struct BusyGuard<'a>(&'a AtomicBool);

impl<'a> BusyGuard<'a> {
    fn acquire(busy: &'a WorkerBusy) -> Result<Self, String> {
        if busy.0.swap(true, Ordering::SeqCst) {
            return Err(tr!("已有 Steam 操作在进行中", "Another Steam operation is already running"));
        }
        Ok(BusyGuard(&busy.0))
    }
}

impl Drop for BusyGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[derive(Clone, Serialize)]
struct ProgressPayload {
    stage: Stage,
    done: usize,
    total: usize,
}

/// 批量取消 / 重新订阅的结果
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchOutcome {
    results: Vec<ItemResult>,
    /// 操作后的列表：在操作前的列表上去掉取消掉的、加上订阅回来的
    cache: CacheFile,
    /// 中途停止的原因（Steam 断开、连续失败）
    aborted: Option<String>,
}

fn unexpected() -> String {
    tr!("Steam 子进程返回了意外的结果", "The Steam worker returned an unexpected result")
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

/// 在后台线程启动 Steam 子进程，把进度转发给前端
async fn run_worker(app: &AppHandle, request: Request) -> Result<Event, AppError> {
    let app2 = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        worker_client::call(&request, |ev| {
            if let Event::Progress { stage, done, total } = ev {
                let payload = ProgressPayload { stage: *stage, done: *done, total: *total };
                let _ = app2.emit("worker-progress", payload);
            }
        })
    })
    .await
    .map_err(|e| AppError::from(tr!("后台任务失败：{e}", "Background task failed: {e}")))?
}

/// 拉取最新列表并写入缓存
async fn fetch_and_cache(app: &AppHandle) -> Result<CacheFile, AppError> {
    let Event::Guides { guides, account } = run_worker(app, Request::List).await? else {
        return Err(unexpected().into());
    };
    let cache = CacheFile { fetched_at: now_secs(), account: Some(account), guides };
    cache::save(app, &cache)?;
    Ok(cache)
}

/// 执行批量操作，并按子进程做完后读到的本地订阅列表纠正每一条的结果。
/// 返回 (每条的结果, 中途停止的原因)
async fn run_batch(app: &AppHandle, request: Request) -> Result<(Vec<ItemResult>, Option<String>), AppError> {
    let subscribe = matches!(request, Request::Subscribe { .. });
    match run_worker(app, request).await? {
        Event::Batch { mut results, aborted, subscribed } => {
            reconcile(&mut results, &subscribed.into_iter().collect(), subscribe);
            Ok((results, aborted))
        }
        _ => Err(unexpected().into()),
    }
}

#[tauri::command]
fn load_cache(app: AppHandle) -> Result<Option<CacheFile>, String> {
    cache::load(&app)
}

#[tauri::command]
async fn refresh_list(app: AppHandle, busy: State<'_, WorkerBusy>) -> Result<CacheFile, AppError> {
    let _guard = BusyGuard::acquire(&busy)?;
    fetch_and_cache(&app).await
}

/// 批量取消订阅：逐条取消 → 核对 → 从列表里去掉取消掉的。
///
/// 不再重新拉整个列表：核对只需要本地订阅 ID（子进程做完就读了），其他指南的详情没变。
#[tauri::command]
async fn unsubscribe(
    app: AppHandle,
    busy: State<'_, WorkerBusy>,
    ids: Vec<u64>,
) -> Result<BatchOutcome, AppError> {
    let _guard = BusyGuard::acquire(&busy)?;

    let requested: Vec<u64> = dedup(ids);
    let old = cache::load(&app)?.ok_or_else(|| tr!("还没有订阅列表，请先刷新", "There’s no subscription list yet. Refresh first."))?;
    let by_id: HashMap<u64, &guide::Guide> = old.guides.iter().map(|g| (g.id, g)).collect();
    let targets: Vec<guide::Guide> = requested
        .iter()
        .filter_map(|id| by_id.get(id).map(|g| (*g).clone()))
        .collect();
    if targets.is_empty() {
        return Err(tr!("选中的指南都已不在订阅列表中，请先刷新", "None of the selected guides are subscribed anymore. Refresh first.").into());
    }

    let ids: Vec<u64> = targets.iter().map(|g| g.id).collect();
    let account = old.account.as_ref().map(|a| a.steam_id.clone());
    let (results, aborted) = run_batch(&app, Request::Unsubscribe { ids, account }).await?;

    let guides = without_unsubscribed(old.guides, &results);
    let cache = CacheFile { fetched_at: old.fetched_at, account: old.account, guides };
    // 存不进去也不影响这次的结果（界面用返回的列表）；下次打开时会重新刷新
    let _ = cache::save(&app, &cache);
    Ok(BatchOutcome { results, cache, aborted })
}

/// 重新订阅（撤销）：逐条订阅 → 核对 → 把订阅回来的加回列表。
/// `guides` 是界面手上这些指南的数据（取消前的详情），加回列表时直接用，不用再向 Steam 查。
/// `account` 是刚才取消订阅时列表所属账号的 SteamID64，和当前登录的不一致时拒绝执行。
#[tauri::command]
async fn resubscribe(
    app: AppHandle,
    busy: State<'_, WorkerBusy>,
    guides: Vec<guide::Guide>,
    account: Option<String>,
) -> Result<BatchOutcome, AppError> {
    let _guard = BusyGuard::acquire(&busy)?;
    let ids = dedup(guides.iter().map(|g| g.id).collect());
    if ids.is_empty() {
        return Err(tr!("没有选择要重新订阅的指南", "No guides selected to resubscribe").into());
    }
    let base = cache::load(&app)?.ok_or_else(|| tr!("还没有订阅列表，请先刷新", "There’s no subscription list yet. Refresh first."))?;
    let (results, aborted) = run_batch(&app, Request::Subscribe { ids, account }).await?;

    let restored = with_resubscribed(base.guides, guides, &results);
    let cache = CacheFile { fetched_at: base.fetched_at, account: base.account, guides: restored };
    let _ = cache::save(&app, &cache);
    Ok(BatchOutcome { results, cache, aborted })
}

/// 取消订阅后的列表：去掉核对后确认已取消的
fn without_unsubscribed(guides: Vec<guide::Guide>, results: &[ItemResult]) -> Vec<guide::Guide> {
    let gone: HashSet<u64> = results.iter().filter(|r| r.ok).map(|r| r.id).collect();
    guides.into_iter().filter(|g| !gone.contains(&g.id)).collect()
}

/// 重新订阅后的列表：把核对后确认已订阅、列表里还没有的加回去
fn with_resubscribed(
    mut list: Vec<guide::Guide>,
    candidates: Vec<guide::Guide>,
    results: &[ItemResult],
) -> Vec<guide::Guide> {
    let back: HashSet<u64> = results.iter().filter(|r| r.ok).map(|r| r.id).collect();
    let mut have: HashSet<u64> = list.iter().map(|g| g.id).collect();
    list.extend(candidates.into_iter().filter(|g| back.contains(&g.id) && have.insert(g.id)));
    list
}

/// 以子进程做完后读到的本地订阅列表为准纠正每一条的结果，两个方向都纠正。
/// `subscribe` 为 true 表示重新订阅（做完应在列表里），false 表示取消订阅（做完应不在）。
///
/// - 报成功但列表不符的算失败；
/// - 报失败（比如等回调超时）但列表其实已经符合的算成功，这样撤销时也会把它们订阅回来。
fn reconcile(results: &mut [ItemResult], present: &HashSet<u64>, subscribe: bool) {
    for r in results.iter_mut() {
        let done = present.contains(&r.id) == subscribe;
        if r.ok && !done {
            r.ok = false;
            r.error = Some(if subscribe {
                tr!("Steam 报告成功，但核对时不在订阅列表里", "Steam reported success, but it wasn’t subscribed when checked")
            } else {
                tr!("Steam 报告成功，但核对时仍在订阅列表里", "Steam reported success, but it was still subscribed when checked")
            });
        } else if !r.ok && done {
            r.ok = true;
            r.error = None;
        }
    }
}

fn dedup(ids: Vec<u64>) -> Vec<u64> {
    let mut seen = HashSet::new();
    ids.into_iter().filter(|id| seen.insert(*id)).collect()
}

/// Dota 2 是否正在运行（运行中取消订阅，游戏里的指南列表可能要重启游戏才更新）
#[tauri::command]
async fn is_dota_running() -> bool {
    tauri::async_runtime::spawn_blocking(|| steam::process_running("dota2.exe"))
        .await
        .unwrap_or(false)
}

/// Steam 客户端进程是否在运行。只看进程，不代表已经登录。
#[tauri::command]
async fn is_steam_running() -> bool {
    tauri::async_runtime::spawn_blocking(|| steam::process_running("steam.exe"))
        .await
        .unwrap_or(false)
}

#[tauri::command]
fn launch_steam() -> Result<(), String> {
    steam::launch()
}

/// Steam 是否已经登录、可以操作。会短暂启动一次 Steam 子进程（不到 1 秒）。
/// 没就绪时返回 Err，内容是原因（没运行 / 没登录）。
#[tauri::command]
async fn steam_ready(app: AppHandle, busy: State<'_, WorkerBusy>) -> Result<Account, AppError> {
    let _guard = BusyGuard::acquire(&busy)?;
    match run_worker(&app, Request::Ping).await? {
        Event::Ready { account } => Ok(account),
        _ => Err(unexpected().into()),
    }
}

/// 界面切换语言时调用，之后的提示文字（包括 Steam 子进程的）用这种语言
#[tauri::command]
fn set_language(lang: String) {
    i18n::set(&lang);
}

/// 退出程序（Steam 没开时的对话框里只有“启动 Steam”和“退出”）
#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 同一时间只开一个窗口：两个窗口同时操作 Steam 会互相干扰。
        // 再次打开时把已有的窗口切到前台。（Steam 子进程不走这里，不受影响）
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .manage(WorkerBusy::default())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_cache,
            refresh_list,
            unsubscribe,
            resubscribe,
            is_dota_running,
            is_steam_running,
            launch_steam,
            steam_ready,
            set_language,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u64, ok: bool) -> ItemResult {
        ItemResult { id, ok, error: if ok { None } else { Some("超时".into()) } }
    }

    fn present(ids: &[u64]) -> HashSet<u64> {
        ids.iter().copied().collect()
    }

    fn guides(ids: &[u64]) -> Vec<guide::Guide> {
        ids.iter().map(|&id| guide::Guide::unavailable(id)).collect()
    }

    fn ids(list: &[guide::Guide]) -> Vec<u64> {
        list.iter().map(|g| g.id).collect()
    }

    #[test]
    fn unsubscribe_is_corrected_both_ways() {
        // 1：报成功、确实不在了；2：报成功、却还在；3：报失败、其实不在了；4：报失败、确实还在
        let mut results = vec![item(1, true), item(2, true), item(3, false), item(4, false)];
        reconcile(&mut results, &present(&[2, 4, 9]), false);
        let oks: Vec<bool> = results.iter().map(|r| r.ok).collect();
        assert_eq!(oks, [true, false, true, false]);
        assert!(results[1].error.is_some());
        assert!(results[2].error.is_none());
        assert_eq!(results[3].error.as_deref(), Some("超时"));
    }

    #[test]
    fn resubscribe_is_corrected_both_ways() {
        // 1：报成功、确实回来了；2：报成功、却不在；3：报失败、其实回来了；4：报失败、确实不在
        let mut results = vec![item(1, true), item(2, true), item(3, false), item(4, false)];
        reconcile(&mut results, &present(&[1, 3, 9]), true);
        let oks: Vec<bool> = results.iter().map(|r| r.ok).collect();
        assert_eq!(oks, [true, false, true, false]);
        assert!(results[1].error.is_some());
        assert!(results[2].error.is_none());
    }

    #[test]
    fn unsubscribed_guides_leave_the_list() {
        // 只去掉确认已取消的（1、3）；失败的（2）和没处理的（4、5）都留着，顺序不变
        let results = vec![item(1, true), item(2, false), item(3, true)];
        assert_eq!(ids(&without_unsubscribed(guides(&[5, 1, 2, 3, 4]), &results)), [5, 2, 4]);
    }

    #[test]
    fn resubscribed_guides_come_back_once() {
        // 确认已订阅的（1、3）加回末尾；失败的（2）不加；列表里已经有的（3）不重复
        let results = vec![item(1, true), item(2, false), item(3, true)];
        let list = with_resubscribed(guides(&[7, 3]), guides(&[1, 2, 3]), &results);
        assert_eq!(ids(&list), [7, 3, 1]);
    }

    #[test]
    fn dedup_keeps_first_order() {
        assert_eq!(dedup(vec![3, 1, 3, 2, 1]), [3, 1, 2]);
    }
}
