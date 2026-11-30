//! 白名单：标记为“保留”的指南 ID，存在应用数据目录的 whitelist.json。
//! 批量取消订阅时会跳过这些指南。

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const FILE_NAME: &str = "whitelist.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct WhitelistFile {
    ids: BTreeSet<u64>,
}

fn path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| format!("找不到应用数据目录：{e}"))?;
    Ok(dir.join(FILE_NAME))
}

pub fn load(app: &AppHandle) -> Result<Vec<u64>, String> {
    let path = path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("读取白名单失败：{e}"))?;
    // 白名单是用户手动维护的数据，损坏时报错而不是静默清空
    let file: WhitelistFile =
        serde_json::from_str(&text).map_err(|e| format!("白名单文件格式错误（{}）：{e}", path.display()))?;
    Ok(file.ids.into_iter().collect())
}

pub fn save(app: &AppHandle, ids: Vec<u64>) -> Result<(), String> {
    let path = path(app)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("创建数据目录失败：{e}"))?;
    }
    let file = WhitelistFile { ids: ids.into_iter().collect() };
    let json = serde_json::to_string_pretty(&file).unwrap();
    // 先写临时文件再改名，避免写到一半时崩溃导致白名单丢失
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| format!("写入白名单失败：{e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("保存白名单失败：{e}"))
}
