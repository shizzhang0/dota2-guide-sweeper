//! 和 Steam 客户端进程本身打交道（不经过 Steamworks API）：
//! 查进程是否在运行、找到 steam.exe 并启动它。

use std::path::PathBuf;
use std::process::Command;

/// 系统自带的 tasklist.exe。用完整路径，免得当前目录或 PATH 里有同名程序被误调用。
fn tasklist_exe() -> PathBuf {
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    root.join("System32").join("tasklist.exe")
}

/// 某个进程是否在运行（按映像名，如 "steam.exe"）。用 tasklist，不弹控制台窗口。
pub fn process_running(image: &str) -> bool {
    let mut cmd = Command::new(tasklist_exe());
    cmd.args(["/FI", &format!("IMAGENAME eq {image}"), "/NH", "/FO", "CSV"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let needle = format!("\"{}\"", image.to_ascii_lowercase());
    cmd.output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains(&needle))
        .unwrap_or(false)
}

/// steam.exe 的位置：先看注册表（Steam 安装时写入），再试默认安装目录。
fn steam_exe() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        use winreg::RegKey;
        use winreg::enums::HKEY_CURRENT_USER;
        if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam") {
            if let Ok(exe) = key.get_value::<String, _>("SteamExe") {
                candidates.push(PathBuf::from(exe));
            }
            if let Ok(dir) = key.get_value::<String, _>("SteamPath") {
                candidates.push(PathBuf::from(dir).join("steam.exe"));
            }
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\Steam\steam.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

/// 启动 Steam。`-silent` 让它直接进托盘、不弹主窗口；需要登录时 Steam 仍会弹出登录窗口。
/// Steam 是独立进程，工具退出后它照常运行。
pub fn launch() -> Result<(), String> {
    let exe = steam_exe().ok_or_else(|| crate::tr!("没有找到 Steam，请确认已经安装了 Steam 客户端", "Couldn’t find Steam. Make sure the Steam client is installed."))?;
    Command::new(&exe)
        .arg("-silent")
        .spawn()
        .map(|_| ())
        .map_err(|e| crate::tr!("启动 Steam 失败（{}）：{e}", "Couldn’t start Steam ({}): {e}", exe.display()))
}
