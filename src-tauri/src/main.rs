// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // 同一个 exe 两种身份：带 --steam-worker 时作为短时运行的 Steam 子进程，
    // 否则启动界面。界面进程本身从不连接 Steam。
    if std::env::args().any(|a| a == sweeper_lib::worker::FLAG) {
        std::process::exit(sweeper_lib::worker::run());
    }
    sweeper_lib::run();
}
