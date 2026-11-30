//! 取消订阅前的备份，存在应用数据目录的 backups/ 下，一次操作一个文件。
//! 撤销（重新订阅）时从这里读。

use std::path::PathBuf;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::guide::Guide;
use crate::protocol::Account;

const DIR_NAME: &str = "backups";
const VERSION: u32 = 1;

/// 备份文件名只能是这个格式，防止前端传进来的名字跳出 backups 目录
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^backup-\d+(-\d+)?\.json$").unwrap());

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFile {
    pub version: u32,
    /// Unix 秒
    pub created_at: u64,
    /// 备份时列表所属的账号；恢复时用来确认没有登录到别的账号
    #[serde(default)]
    pub account: Option<Account>,
    pub guides: Vec<Guide>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub name: String,
    pub created_at: u64,
    pub count: usize,
    pub account: Option<Account>,
}

fn dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app.path().app_data_dir().map_err(|e| format!("找不到应用数据目录：{e}"))?;
    Ok(base.join(DIR_NAME))
}

/// 写一份新备份。文件名带时间戳，同一秒内重复时加序号。
pub fn create(
    app: &AppHandle,
    created_at: u64,
    account: Option<Account>,
    guides: Vec<Guide>,
) -> Result<BackupInfo, String> {
    let dir = dir(app)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建备份目录失败：{e}"))?;

    let mut name = format!("backup-{created_at}.json");
    let mut n = 1;
    while dir.join(&name).exists() {
        name = format!("backup-{created_at}-{n}.json");
        n += 1;
    }
    let count = guides.len();
    let file = BackupFile { version: VERSION, created_at, account: account.clone(), guides };
    let json = serde_json::to_string_pretty(&file).unwrap();
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, json).map_err(|e| format!("写入备份失败：{e}"))?;
    std::fs::rename(&tmp, dir.join(&name)).map_err(|e| format!("保存备份失败：{e}"))?;
    Ok(BackupInfo { name, created_at, count, account })
}

/// 所有备份，从新到旧。读不了的文件跳过并记日志。
pub fn list(app: &AppHandle) -> Result<Vec<BackupInfo>, String> {
    let dir = dir(app)?;
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| format!("读取备份目录失败：{e}"))? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        if !NAME.is_match(&name) {
            continue;
        }
        match read(&dir.join(&name)) {
            Ok(f) => out.push(BackupInfo {
                name,
                created_at: f.created_at,
                count: f.guides.len(),
                account: f.account,
            }),
            Err(e) => log::warn!("跳过无法读取的备份 {name}：{e}"),
        }
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at).then_with(|| b.name.cmp(&a.name)));
    Ok(out)
}

pub fn load(app: &AppHandle, name: &str) -> Result<BackupFile, String> {
    if !NAME.is_match(name) {
        return Err(format!("备份文件名不合法：{name}"));
    }
    read(&dir(app)?.join(name))
}

fn read(path: &std::path::Path) -> Result<BackupFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("读取备份失败：{e}"))?;
    let mut file: BackupFile = serde_json::from_str(&text).map_err(|e| format!("备份格式错误：{e}"))?;
    file.guides.iter_mut().for_each(Guide::derive_fields);
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_pattern_blocks_path_traversal() {
        assert!(NAME.is_match("backup-1796001551.json"));
        assert!(NAME.is_match("backup-1796001551-2.json"));
        assert!(!NAME.is_match("../cache.json"));
        assert!(!NAME.is_match("backup-1/../../x.json"));
        assert!(!NAME.is_match("backup-1796001551.json.tmp"));
        assert!(!NAME.is_match("whitelist.json"));
    }
}
