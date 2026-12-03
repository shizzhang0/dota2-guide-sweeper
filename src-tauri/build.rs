use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    embed_steam_dll();
    tauri_build::build()
}

/// 单 exe：steam_api64.dll 编进 exe 里（见 src/steam_dll.rs），不再放在 exe 旁边。
///
/// - 通过 `cargo metadata` 找到 steamworks-sys 源码里 SDK 自带的 dll，
///   把路径通过环境变量 `STEAM_API_DLL` 交给 `include_bytes!`。
/// - 链接时让 Windows 延迟加载这个 dll（/DELAYLOAD）：exe 启动时不找它，
///   等 Steam 子进程第一次调用 Steam API 时才加载，那时 dll 已经被解压出来了。
fn embed_steam_dll() {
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

    assert!(dll.exists(), "找不到 {}", dll.display());

    println!("cargo:rustc-env=STEAM_API_DLL={}", dll.display());
    println!("cargo:rustc-link-arg=/DELAYLOAD:steam_api64.dll");
    // 延迟加载需要 MSVC 自带的 delayimp.lib
    println!("cargo:rustc-link-arg=delayimp.lib");
    println!("cargo:rerun-if-changed={}", dll.display());
    // steamworks 升级后 dll 换了位置，上面那行只盯着旧路径；盯住 Cargo.lock 才会重新找一次
    println!("cargo:rerun-if-changed=Cargo.lock");
}
