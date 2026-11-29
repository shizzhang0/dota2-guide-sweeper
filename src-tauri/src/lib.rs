pub mod cache;
pub mod guide;
pub mod protocol;
pub mod worker;
mod worker_client;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use cache::CacheFile;
use protocol::{Event, Request};

/// 同一时间只允许一个 Steam 子进程
#[derive(Default)]
struct WorkerBusy(AtomicBool);

#[derive(Clone, Serialize)]
struct ProgressPayload {
    done: usize,
    total: usize,
}

#[tauri::command]
fn load_cache(app: AppHandle) -> Result<Option<CacheFile>, String> {
    cache::load(&app)
}

#[tauri::command]
async fn refresh_list(app: AppHandle, busy: State<'_, WorkerBusy>) -> Result<CacheFile, String> {
    if busy.0.swap(true, Ordering::SeqCst) {
        return Err("已有 Steam 操作在进行中".into());
    }
    let app2 = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        worker_client::call(&Request::List, |ev| {
            if let Event::Progress { done, total } = ev {
                let _ = app2.emit("worker-progress", ProgressPayload { done: *done, total: *total });
            }
        })
    })
    .await
    .map_err(|e| format!("后台任务失败：{e}"));
    busy.0.store(false, Ordering::SeqCst);

    let Event::Guides { guides } = result?? else {
        return Err("Steam 子进程返回了意外的结果".into());
    };
    let fetched_at = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let cache = CacheFile { fetched_at, guides };
    cache::save(&app, &cache)?;
    Ok(cache)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
        .invoke_handler(tauri::generate_handler![load_cache, refresh_list])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
