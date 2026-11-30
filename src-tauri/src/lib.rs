pub mod backup;
pub mod cache;
pub mod guide;
pub mod protocol;
mod steam;
mod whitelist;
pub mod worker;
mod worker_client;

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use backup::{BackupFile, BackupInfo};
use cache::CacheFile;
use protocol::{Account, Event, ItemResult, Request, Stage};

/// 同一时间只允许一个 Steam 操作
#[derive(Default)]
struct WorkerBusy(AtomicBool);

/// 占用期间持有；不管从哪条路径返回都会释放
struct BusyGuard<'a>(&'a AtomicBool);

impl<'a> BusyGuard<'a> {
    fn acquire(busy: &'a WorkerBusy) -> Result<Self, String> {
        if busy.0.swap(true, Ordering::SeqCst) {
            return Err("已有 Steam 操作在进行中".into());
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
    /// 取消订阅前写的备份；重新订阅时为空
    backup: Option<BackupInfo>,
    /// 因为在白名单里而跳过的数量
    skipped_whitelisted: usize,
    /// 操作后的最新列表
    cache: CacheFile,
    /// 操作后重新拉列表失败时的原因（这时 cache 是根据结果推算的）
    refresh_error: Option<String>,
    /// 中途停止的原因（Steam 断开、连续失败）
    aborted: Option<String>,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

/// 在后台线程启动 Steam 子进程，把进度转发给前端
async fn run_worker(app: &AppHandle, request: Request) -> Result<Event, String> {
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
    .map_err(|e| format!("后台任务失败：{e}"))?
}

/// 拉取最新列表并写入缓存
async fn fetch_and_cache(app: &AppHandle) -> Result<CacheFile, String> {
    let Event::Guides { guides, account } = run_worker(app, Request::List).await? else {
        return Err("Steam 子进程返回了意外的结果".into());
    };
    let cache = CacheFile { fetched_at: now_secs(), account: Some(account), guides };
    cache::save(app, &cache)?;
    Ok(cache)
}

/// 返回 (每条的结果, 中途停止的原因)
async fn run_batch(app: &AppHandle, request: Request) -> Result<(Vec<ItemResult>, Option<String>), String> {
    match run_worker(app, request).await? {
        Event::Batch { results, aborted } => Ok((results, aborted)),
        _ => Err("Steam 子进程返回了意外的结果".into()),
    }
}

#[tauri::command]
fn load_cache(app: AppHandle) -> Result<Option<CacheFile>, String> {
    cache::load(&app)
}

#[tauri::command]
async fn refresh_list(app: AppHandle, busy: State<'_, WorkerBusy>) -> Result<CacheFile, String> {
    let _guard = BusyGuard::acquire(&busy)?;
    fetch_and_cache(&app).await
}

/// 批量取消订阅：过滤白名单 → 写备份 → 逐条取消 → 重新拉列表核对。
#[tauri::command]
async fn unsubscribe(
    app: AppHandle,
    busy: State<'_, WorkerBusy>,
    ids: Vec<u64>,
) -> Result<BatchOutcome, String> {
    let _guard = BusyGuard::acquire(&busy)?;

    // 前端已经排除过白名单，这里再排除一次，防止界面状态和文件不一致
    let listed: HashSet<u64> = whitelist::load(&app)?.into_iter().collect();
    let requested: Vec<u64> = dedup(ids);
    let skipped_whitelisted = requested.iter().filter(|id| listed.contains(id)).count();

    let old = cache::load(&app)?.ok_or("还没有订阅列表，请先刷新")?;
    let by_id: HashMap<u64, &guide::Guide> = old.guides.iter().map(|g| (g.id, g)).collect();
    let targets: Vec<guide::Guide> = requested
        .iter()
        .filter(|id| !listed.contains(id))
        .filter_map(|id| by_id.get(id).map(|g| (*g).clone()))
        .collect();
    if targets.is_empty() {
        return Err("没有需要取消的指南（选中的都在白名单里，或已不在订阅列表中）".into());
    }

    // 先备份，备份失败就不动订阅
    let backup = backup::create(&app, now_secs(), old.account.clone(), targets.clone())?;
    let ids: Vec<u64> = targets.iter().map(|g| g.id).collect();
    let account = old.account.as_ref().map(|a| a.steam_id.clone());
    let (mut results, aborted) = run_batch(&app, Request::Unsubscribe { ids, account }).await?;

    let (cache, refresh_error) = match fetch_and_cache(&app).await {
        Ok(c) => {
            let still: HashSet<u64> = c.guides.iter().map(|g| g.id).collect();
            for r in results.iter_mut().filter(|r| r.ok && still.contains(&r.id)) {
                r.ok = false;
                r.error = Some("Steam 报告成功，但刷新后仍在订阅列表里".into());
            }
            (c, None)
        }
        Err(e) => {
            // 拉列表失败：按回调结果从旧缓存里删掉，下次刷新会纠正
            let gone: HashSet<u64> = results.iter().filter(|r| r.ok).map(|r| r.id).collect();
            let guides = old.guides.into_iter().filter(|g| !gone.contains(&g.id)).collect();
            let c = CacheFile { fetched_at: old.fetched_at, account: old.account, guides };
            let _ = cache::save(&app, &c);
            (c, Some(e))
        }
    };

    Ok(BatchOutcome { results, backup: Some(backup), skipped_whitelisted, cache, refresh_error, aborted })
}

/// 重新订阅（撤销）：逐条订阅 → 重新拉列表核对。
/// `account` 是备份所属账号的 SteamID64，和当前登录的不一致时拒绝执行。
#[tauri::command]
async fn resubscribe(
    app: AppHandle,
    busy: State<'_, WorkerBusy>,
    ids: Vec<u64>,
    account: Option<String>,
) -> Result<BatchOutcome, String> {
    let _guard = BusyGuard::acquire(&busy)?;
    let ids = dedup(ids);
    if ids.is_empty() {
        return Err("没有选择要重新订阅的指南".into());
    }
    let (mut results, aborted) = run_batch(&app, Request::Subscribe { ids, account }).await?;

    let (cache, refresh_error) = match fetch_and_cache(&app).await {
        Ok(c) => {
            let present: HashSet<u64> = c.guides.iter().map(|g| g.id).collect();
            for r in results.iter_mut().filter(|r| r.ok && !present.contains(&r.id)) {
                r.ok = false;
                r.error = Some("Steam 报告成功，但刷新后不在订阅列表里".into());
            }
            (c, None)
        }
        Err(e) => {
            let empty = CacheFile { fetched_at: 0, account: None, guides: Vec::new() };
            let c = cache::load(&app)?.unwrap_or(empty);
            (c, Some(e))
        }
    };

    Ok(BatchOutcome { results, backup: None, skipped_whitelisted: 0, cache, refresh_error, aborted })
}

fn dedup(ids: Vec<u64>) -> Vec<u64> {
    let mut seen = HashSet::new();
    ids.into_iter().filter(|id| seen.insert(*id)).collect()
}

#[tauri::command]
fn list_backups(app: AppHandle) -> Result<Vec<BackupInfo>, String> {
    backup::list(&app)
}

#[tauri::command]
fn load_backup(app: AppHandle, name: String) -> Result<BackupFile, String> {
    backup::load(&app, &name)
}

#[tauri::command]
fn load_whitelist(app: AppHandle) -> Result<Vec<u64>, String> {
    whitelist::load(&app)
}

#[tauri::command]
fn save_whitelist(app: AppHandle, ids: Vec<u64>) -> Result<(), String> {
    whitelist::save(&app, ids)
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
async fn steam_ready(app: AppHandle, busy: State<'_, WorkerBusy>) -> Result<Account, String> {
    let _guard = BusyGuard::acquire(&busy)?;
    match run_worker(&app, Request::Ping).await? {
        Event::Ready { account } => Ok(account),
        _ => Err("Steam 子进程返回了意外的结果".into()),
    }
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
            list_backups,
            load_backup,
            load_whitelist,
            save_whitelist,
            is_dota_running,
            is_steam_running,
            launch_steam,
            steam_ready
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
