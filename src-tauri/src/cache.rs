//! 上次拉取的订阅列表，存在应用数据目录的 cache.json。
//! 打开工具时先显示缓存，不用每次都等 Steam。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::guide::Guide;
use crate::protocol::Account;

const FILE_NAME: &str = "cache.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheFile {
    /// 拉取时间（Unix 秒）
    pub fetched_at: u64,
    /// 列表所属的 Steam 账号；旧版缓存没有这一项
    #[serde(default)]
    pub account: Option<Account>,
    pub guides: Vec<Guide>,
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| crate::tr!("找不到应用数据目录：{e}", "Couldn’t find the app data folder: {e}"))?;
    Ok(dir.join(FILE_NAME))
}

pub fn load(app: &AppHandle) -> Result<Option<CacheFile>, String> {
    let path = path(app)?;
    if !path.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| crate::tr!("读取缓存失败：{e}", "Couldn’t read the cache: {e}"))?;
    match serde_json::from_str::<CacheFile>(&text) {
        Ok(mut c) => {
            // 解析规则可能更新过，读缓存时按当前规则重新计算
            c.guides.iter_mut().for_each(Guide::derive_fields);
            Ok(Some(c))
        }
        Err(e) => {
            // 格式变了或文件损坏：当作没有缓存，下次刷新会覆盖
            log::warn!("缓存无法解析，忽略：{e}");
            Ok(None)
        }
    }
}

pub fn save(app: &AppHandle, cache: &CacheFile) -> Result<(), String> {
    let path = path(app)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| crate::tr!("创建数据目录失败：{e}", "Couldn’t create the data folder: {e}"))?;
    }
    let json = serde_json::to_string(cache).unwrap();
    // 先写临时文件再替换：写到一半崩溃也不会留下坏的缓存，读的时候也不会读到写了一半的
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)
        .and_then(|_| std::fs::rename(&tmp, &path))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            crate::tr!("写入缓存失败：{e}", "Couldn’t write the cache: {e}")
        })
}
