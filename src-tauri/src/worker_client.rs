//! 界面进程这一侧：启动 Steam 子进程，发送请求，逐行读取事件。

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

use crate::protocol::{Event, LINE_PREFIX, Request};
use crate::worker::FLAG;

/// 启动子进程执行 `request`。每收到一条事件就调用 `on_event`，
/// 返回最后一条终态事件（`guides`，或由 `error` 转成的 `Err`）。
pub fn call(request: &Request, mut on_event: impl FnMut(&Event)) -> Result<Event, String> {
    let exe = std::env::current_exe().map_err(|e| crate::tr!("找不到程序路径：{e}", "Couldn’t find the program path: {e}"))?;
    let mut cmd = Command::new(exe);
    cmd.arg(FLAG)
        // 子进程的提示文字和界面用同一种语言
        .env(crate::i18n::ENV, crate::i18n::code())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn().map_err(|e| crate::tr!("启动 Steam 子进程失败：{e}", "Couldn’t start the Steam worker: {e}"))?;

    {
        let mut stdin = child.stdin.take().unwrap();
        let line = serde_json::to_string(request).unwrap();
        writeln!(stdin, "{line}").map_err(|e| crate::tr!("发送请求失败：{e}", "Couldn’t send the request: {e}"))?;
    } // 关闭 stdin

    let mut last: Option<Event> = None;
    for line in BufReader::new(child.stdout.take().unwrap()).lines() {
        let Ok(line) = line else { break };
        let Some(json) = line.strip_prefix(LINE_PREFIX) else { continue };
        match serde_json::from_str::<Event>(json) {
            Ok(ev @ Event::Progress { .. }) => on_event(&ev),
            Ok(ev) => last = Some(ev),
            Err(e) => log::warn!("无法解析子进程输出 {json:?}: {e}"),
        }
    }

    let mut stderr = String::new();
    if let Some(mut s) = child.stderr.take() {
        let _ = s.read_to_string(&mut stderr);
    }
    let status = child.wait().map_err(|e| crate::tr!("等待子进程失败：{e}", "Couldn’t wait for the worker: {e}"))?;

    match last {
        Some(Event::Error { message }) => Err(message),
        Some(ev) => Ok(ev),
        None => {
            let detail = stderr
                .lines()
                .last()
                .map(|l| crate::tr!("：{l}", ": {l}"))
                .unwrap_or_default();
            Err(crate::tr!("Steam 子进程异常退出（{status}）{detail}", "The Steam worker exited unexpectedly ({status}){detail}"))
        }
    }
}
