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
    /// 操作后的最新列表
    cache: CacheFile,
    /// 操作后重新拉列表失败时的原因（这时 cache 是根据结果推算的）
    refresh_error: Option<String>,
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

/// 返回 (每条的结果, 中途停止的原因)
async fn run_batch(app: &AppHandle, request: Request) -> Result<(Vec<ItemResult>, Option<String>), AppError> {
    match run_worker(app, request).await? {
        Event::Batch { results, aborted } => Ok((results, aborted)),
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

/// 批量取消订阅：逐条取消 → 重新拉列表核对。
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
    let (mut results, aborted) = run_batch(&app, Request::Unsubscribe { ids, account }).await?;

    let (cache, refresh_error) = match fetch_and_cache(&app).await {
        Ok(c) => {
            reconcile(&mut results, &c, false);
            (c, None)
        }
        Err(e) => {
            // 拉列表失败：按回调结果从旧缓存里删掉，下次刷新会纠正
            let gone: HashSet<u64> = results.iter().filter(|r| r.ok).map(|r| r.id).collect();
            let guides = old.guides.into_iter().filter(|g| !gone.contains(&g.id)).collect();
            let c = CacheFile { fetched_at: old.fetched_at, account: old.account, guides };
            let _ = cache::save(&app, &c);
            (c, Some(e.message))
        }
    };

    Ok(BatchOutcome { results, cache, refresh_error, aborted })
}

/// 重新订阅（撤销）：逐条订阅 → 重新拉列表核对。
/// `account` 是刚才取消订阅时列表所属账号的 SteamID64，和当前登录的不一致时拒绝执行。
#[tauri::command]
async fn resubscribe(
    app: AppHandle,
    busy: State<'_, WorkerBusy>,
    ids: Vec<u64>,
    account: Option<String>,
) -> Result<BatchOutcome, AppError> {
    let _guard = BusyGuard::acquire(&busy)?;
    let ids = dedup(ids);
    if ids.is_empty() {
        return Err(tr!("没有选择要重新订阅的指南", "No guides selected to resubscribe").into());
    }
    let (mut results, aborted) = run_batch(&app, Request::Subscribe { ids, account }).await?;

    let (cache, refresh_error) = match fetch_and_cache(&app).await {
        Ok(c) => {
            reconcile(&mut results, &c, true);
            (c, None)
        }
        Err(e) => {
            // 拉列表失败：返回旧缓存，界面按结果把订阅回来的补上。
            // 旧缓存也读不了时返回空列表（界面会改用自己手上的列表），不能因此把已经做完的结果丢掉
            let empty = CacheFile { fetched_at: 0, account: None, guides: Vec::new() };
            let c = cache::load(&app).ok().flatten().unwrap_or(empty);
            (c, Some(e.message))
        }
    };

    Ok(BatchOutcome { results, cache, refresh_error, aborted })
}

/// 以刷新后的列表为准纠正每一条的结果，两个方向都纠正。`subscribe` 为 true 表示重新订阅（做完应在列表里），
/// false 表示取消订阅（做完应不在）。
///
/// - 报成功但列表不符的算失败；
/// - 报失败（比如等回调超时）但列表其实已经符合的算成功，这样撤销时也会把它们订阅回来。
fn reconcile(results: &mut [ItemResult], refreshed: &CacheFile, subscribe: bool) {
    let present: HashSet<u64> = refreshed.guides.iter().map(|g| g.id).collect();
    for r in results.iter_mut() {
        let done = present.contains(&r.id) == subscribe;
        if r.ok && !done {
            r.ok = false;
            r.error = Some(if subscribe {
                tr!("Steam 报告成功，但刷新后不在订阅列表里", "Steam reported success, but it isn’t subscribed after refreshing")
            } else {
                tr!("Steam 报告成功，但刷新后仍在订阅列表里", "Steam reported success, but it’s still subscribed after refreshing")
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

    fn list(ids: &[u64]) -> CacheFile {
        CacheFile { fetched_at: 0, account: None, guides: ids.iter().map(|&id| guide::Guide::unavailable(id)).collect() }
    }

    #[test]
    fn unsubscribe_is_corrected_both_ways() {
        // 1：报成功、确实不在了；2：报成功、却还在；3：报失败、其实不在了；4：报失败、确实还在
        let mut results = vec![item(1, true), item(2, true), item(3, false), item(4, false)];
        reconcile(&mut results, &list(&[2, 4, 9]), false);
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
        reconcile(&mut results, &list(&[1, 3, 9]), true);
        let oks: Vec<bool> = results.iter().map(|r| r.ok).collect();
        assert_eq!(oks, [true, false, true, false]);
        assert!(results[1].error.is_some());
        assert!(results[2].error.is_none());
    }

    #[test]
    fn dedup_keeps_first_order() {
        assert_eq!(dedup(vec![3, 1, 3, 2, 1]), [3, 1, 2]);
    }
}
