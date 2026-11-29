use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    copy_steam_dll();
    tauri_build::build()
}

/// steamworks-sys 只把 steam_api64.dll 复制到它自己的 OUT_DIR，
/// 而 exe 运行时需要 dll 就在旁边（隐式链接，启动即加载）。
/// 这里通过 `cargo metadata` 找到 steamworks-sys 的源码目录，
/// 把 SDK 自带的 dll 复制到 target/<profile>/ 下。
fn copy_steam_dll() {
    let target = std::env::var("TARGET").unwrap();
    if !target.contains("windows") {
        return;
    }
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    // --filter-platform：只解析本平台依赖，否则会要求下载 Android 等平台的包
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .args(["--filter-platform", &target, "--manifest-path"])
        .arg(manifest_dir.join("Cargo.toml"))
        .output()
        .expect("运行 cargo metadata 失败");
    assert!(output.status.success(), "cargo metadata 失败：{}", String::from_utf8_lossy(&output.stderr));

    let meta: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let sys_manifest = meta["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["name"] == "steamworks-sys")
        .and_then(|p| p["manifest_path"].as_str())
        .expect("依赖里找不到 steamworks-sys");

    let dll = Path::new(sys_manifest)
        .parent()
        .unwrap()
        .join("lib/steam/redistributable_bin/win64/steam_api64.dll");

    // OUT_DIR = target/<profile>/build/<crate>-<hash>/out，往上三级就是 target/<profile>/
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let profile_dir = out_dir.ancestors().nth(3).unwrap();
    std::fs::copy(&dll, profile_dir.join("steam_api64.dll"))
        .unwrap_or_else(|e| panic!("复制 {} 失败：{e}", dll.display()));

    println!("cargo:rerun-if-changed={}", dll.display());
}
