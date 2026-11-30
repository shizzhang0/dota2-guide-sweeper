//! 界面进程与 Steam 子进程之间的协议。
//!
//! 界面进程往子进程 stdin 写一行 JSON 请求；子进程往 stdout 写若干行事件，
//! 每行以 [`LINE_PREFIX`] 开头（steam_api 自己也会往 stdout 打日志，靠前缀区分）。
//! 最后一条事件是 `guides`、`batch` 或 `error`，随后子进程退出。

use serde::{Deserialize, Serialize};

use crate::guide::Guide;

pub const LINE_PREFIX: &str = "@@sweeper ";

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Request {
    /// 拉取全部订阅及详情
    List,
    /// 逐条取消订阅
    Unsubscribe { ids: Vec<u64> },
    /// 逐条重新订阅（撤销）
    Subscribe { ids: Vec<u64> },
}

/// 进度条显示的阶段
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    /// 查询指南详情
    Details,
    /// 获取作者昵称
    Names,
    /// 取消订阅
    Unsubscribe,
    /// 重新订阅
    Subscribe,
}

/// 单条取消 / 订阅的结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemResult {
    pub id: u64,
    pub ok: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Progress { stage: Stage, done: usize, total: usize },
    Guides { guides: Vec<Guide> },
    Batch { results: Vec<ItemResult> },
    Error { message: String },
}
