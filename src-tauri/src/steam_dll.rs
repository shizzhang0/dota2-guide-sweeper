//! 单 exe：Valve 的 steam_api64.dll 编进 exe 里。
//!
//! exe 链接时对这个 dll 用了延迟加载（见 build.rs），启动时不需要它。
//! Steam 子进程第一次调用 Steam API 之前，先把它解压到数据目录并加载；
//! 之后 Windows 的延迟加载按名字找到的就是这个已经加载的 dll。
//! 界面进程从不调用 Steam API，所以从不解压、也不加载它。

use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

static DLL: &[u8] = include_bytes!(env!("STEAM_API_DLL"));
const DLL_NAME: &str = "steam_api64.dll";
/// 和 tauri.conf.json 的 identifier 一致，界面进程的数据目录也是这个
const IDENTIFIER: &str = "io.github.shizzhang0.dota2-guide-sweeper";

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut std::ffi::c_void;
}

/// 解压（内容不同或不存在时）并加载 dll。要在任何 Steam API 调用之前执行
pub fn ensure_loaded() -> Result<(), String> {
    let dir = data_dir().ok_or_else(|| crate::tr!("找不到 %APPDATA% 目录", "Couldn’t find the %APPDATA% folder"))?;
    let path = extract(&dir).map_err(|e| {
        crate::tr!("准备 Steam 运行库失败（{}）：{e}", "Couldn’t prepare the Steam runtime ({}): {e}", dir.display())
    })?;
    load(&path)
}

fn data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(IDENTIFIER))
}

/// 按内容区分的子目录名。换了版本的 dll 放进新目录，不用覆盖旧的：
/// 旧文件可能正被还没退出的旧子进程占用，覆盖会失败。
/// 文件名本身不能改，延迟加载是按 `steam_api64.dll` 这个名字找已加载模块的。
fn version_dir_name() -> String {
    // FNV-1a，只用来区分版本
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in DLL {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("steam-{h:016x}")
}

/// 删掉旧版本留下的 dll（占用中删不掉就算了，下次再删）
fn remove_old_versions(dir: &Path, keep: &str) {
    let _ = std::fs::remove_file(dir.join(DLL_NAME)); // 早期版本直接放在数据目录下
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("steam-") && name != keep && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

fn extract(data_dir: &Path) -> std::io::Result<PathBuf> {
    let version = version_dir_name();
    let dir = data_dir.join(&version);
    let path = dir.join(DLL_NAME);
    // 已经是同一个文件就不用再写（可能正被别的进程用着，写不了）
    if std::fs::read(&path).is_ok_and(|b| b == DLL) {
        return Ok(path);
    }
    std::fs::create_dir_all(&dir)?;
    remove_old_versions(data_dir, &version);
    // 先写临时文件再改名，避免写到一半留下坏文件
    let tmp = dir.join(format!("{DLL_NAME}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, DLL)?;
    let renamed = std::fs::rename(&tmp, &path);
    if renamed.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    renamed.map(|_| path)
}

fn load(path: &Path) -> Result<(), String> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    // SAFETY: wide 是以 0 结尾的 UTF-16 路径，调用期间一直有效
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        let e = std::io::Error::last_os_error();
        return Err(crate::tr!("加载 Steam 运行库失败（{}）：{e}", "Couldn’t load the Steam runtime ({}): {e}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_dll_is_a_pe_file() {
        assert!(DLL.len() > 100_000);
        assert_eq!(&DLL[..2], b"MZ");
    }

    #[test]
    fn extract_writes_once_and_reuses() {
        let dir = std::env::temp_dir().join(format!("sweeper-dll-test-{}", std::process::id()));
        let path = extract(&dir).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), DLL);
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        // 第二次内容一样，不会重写
        extract(&dir).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), modified);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 界面进程的数据目录由 Tauri 按 tauri.conf.json 的 identifier 决定，子进程用的是这里的常量，两者必须一致，
    /// 否则 dll 和 cache.json 会分到两个目录
    #[test]
    fn identifier_matches_tauri_conf() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"].as_str(), Some(IDENTIFIER));
    }
}
