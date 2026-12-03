//! 界面进程这一侧：启动 Steam 子进程，发送请求，逐行读取事件。

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::protocol::{AppError, Event, LINE_PREFIX, Request};
use crate::worker::FLAG;

/// 子进程这么久一行输出都没有就当它卡住了（Steam 在更新、卡在弹窗等），结束它。
/// 正常情况下最慢的一步是单条取消订阅连续重试，约 50 秒。
const IDLE_TIMEOUT: Duration = Duration::from_secs(120);
/// 错误输出只留最后这么多字节，用来在异常退出时说明原因
const STDERR_KEEP: usize = 4096;

/// 启动子进程执行 `request`。每收到一条事件就调用 `on_event`，
/// 返回最后一条终态事件（`guides`，或由 `error` 转成的 `Err`，带上子进程给的错误代码）。
pub fn call(request: &Request, mut on_event: impl FnMut(&Event)) -> Result<Event, AppError> {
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

    // stdin 写完请求后不关，一直开到子进程结束：界面进程退出或崩溃时它自动关闭，
    // 子进程读到结尾就跟着退出（见 worker::exit_when_parent_gone）
    let mut stdin = child.stdin.take().unwrap();
    let line = serde_json::to_string(request).unwrap();
    if let Err(e) = writeln!(stdin, "{line}").and_then(|_| stdin.flush()) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(crate::tr!("发送请求失败：{e}", "Couldn’t send the request: {e}").into());
    }

    // 错误输出单独一个线程读，免得它写满缓冲区把子进程卡住
    let stderr = child.stderr.take().unwrap();
    let stderr_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = BufReader::new(stderr).read_to_end(&mut buf);
        let tail = &buf[buf.len().saturating_sub(STDERR_KEEP)..];
        String::from_utf8_lossy(tail).into_owned()
    });

    // 标准输出也在线程里读，这边带超时地等；Steam 自己的日志可能不是 UTF-8，按字节读、坏字符替换掉
    let stdout = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(String::from_utf8_lossy(&buf).trim_end().to_owned()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let mut last: Option<Event> = None;
    loop {
        let line = match rx.recv_timeout(IDLE_TIMEOUT) {
            Ok(line) => line,
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AppError::from(crate::tr!(
                    "Steam 超过 {} 秒没有响应，操作已停止。请确认 Steam 正常后刷新列表再试。",
                    "Steam didn’t respond for {} seconds, so the operation was stopped. Make sure Steam is working, then refresh the list and try again.",
                    IDLE_TIMEOUT.as_secs()
                )));
            }
        };
        let Some(json) = line.strip_prefix(LINE_PREFIX) else { continue };
        match serde_json::from_str::<Event>(json) {
            Ok(ev @ Event::Progress { .. }) => on_event(&ev),
            Ok(ev) => last = Some(ev),
            Err(e) => log::warn!("无法解析子进程输出 {json:?}: {e}"),
        }
    }

    let status = child.wait().map_err(|e| crate::tr!("等待子进程失败：{e}", "Couldn’t wait for the worker: {e}"))?;
    drop(stdin);
    let stderr = stderr_reader.join().unwrap_or_default();

    match last {
        Some(Event::Error { message, code }) => Err(AppError { message, code }),
        Some(ev) => Ok(ev),
        None => {
            let detail = stderr
                .lines()
                .last()
                .map(|l| crate::tr!("：{l}", ": {l}"))
                .unwrap_or_default();
            Err(crate::tr!("Steam 子进程异常退出（{status}）{detail}", "The Steam worker exited unexpectedly ({status}){detail}").into())
        }
    }
}
