//! 界面进程与 Steam 子进程之间的协议。
//!
//! 界面进程往子进程 stdin 写一行 JSON 请求；子进程往 stdout 写若干行事件，
//! 每行以 [`LINE_PREFIX`] 开头（steam_api 自己也会往 stdout 打日志，靠前缀区分）。
//! 最后一条事件是 `guides` 或 `error`，随后子进程退出。

use serde::{Deserialize, Serialize};

use crate::guide::Guide;

pub const LINE_PREFIX: &str = "@@sweeper ";

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    /// 拉取全部订阅及详情
    List,
}

/// 刷新列表分两个阶段，进度条分别显示
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// 查询指南详情
    Details,
    /// 获取作者昵称
    Names,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Progress { stage: Stage, done: usize, total: usize },
    Guides { guides: Vec<Guide> },
    Error { message: String },
}
