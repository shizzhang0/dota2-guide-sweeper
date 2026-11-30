//! Steam 子进程：连接 Steam（appid 570）→ 执行一个请求 → 退出。
//!
//! 只在执行操作的这几秒到几分钟里占用 Steam。连接期间 Steam 会认为
//! Dota 2 正在运行，此时从 Steam 启动 Dota 2 会失败（已实测）。

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use steamworks::{
    AppIDs, AppId, Client, PublishedFileId, QueryHandle, SteamId, UGCType, UserList,
    UserListOrder,
};

use crate::guide::Guide;
use crate::protocol::{Event, ItemResult, LINE_PREFIX, Request, Stage};

pub const FLAG: &str = "--steam-worker";

const DOTA2_APP_ID: u32 = 570;
/// CreateQueryUGCDetailsRequest 单次最多 50 条（kNumUGCResultsPerPage）
const QUERY_PAGE: usize = 50;
const CALL_TIMEOUT: Duration = Duration::from_secs(30);
/// 订阅列表最多翻这么多页（50 × 200 = 1 万条），防止服务器异常时死循环
const MAX_USER_LIST_PAGES: u32 = 200;
/// 等作者昵称的最长时间，超时的留空
const NAMES_TIMEOUT: Duration = Duration::from_secs(10);
/// Steam 还没拿到昵称时 GetFriendPersonaName 返回的占位符
const UNKNOWN_NAME: &str = "[unknown]";
/// 批量操作时两条之间的间隔（Steam 的频率限制不明，保守一点）
const BATCH_INTERVAL: Duration = Duration::from_millis(200);
/// 单条失败后最多重试几次
const BATCH_RETRIES: u32 = 2;

fn emit(event: &Event) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{LINE_PREFIX}{}", serde_json::to_string(event).unwrap());
    let _ = out.flush();
}

/// 子进程入口，返回进程退出码。
pub fn run() -> i32 {
    let mut line = String::new();
    if let Err(e) = std::io::stdin().lock().read_line(&mut line) {
        emit(&Event::Error { message: format!("读取请求失败：{e}") });
        return 1;
    }
    let request: Request = match serde_json::from_str(line.trim()) {
        Ok(r) => r,
        Err(e) => {
            emit(&Event::Error { message: format!("请求格式错误：{e}") });
            return 1;
        }
    };

    let client = match Client::init_app(DOTA2_APP_ID) {
        Ok(c) => c,
        Err(e) => {
            emit(&Event::Error {
                message: format!("连接 Steam 失败，请确认 Steam 客户端已登录并在运行（{e:?}）"),
            });
            return 2;
        }
    };

    let result = match request {
        Request::List => list(&client),
        Request::Unsubscribe { ids } => Ok(batch(&client, &ids, false)),
        Request::Subscribe { ids } => Ok(batch(&client, &ids, true)),
    };
    match result {
        Ok(event) => {
            emit(&event);
            0
        }
        Err(message) => {
            emit(&Event::Error { message });
            1
        }
    }
}

/// 一边泵 Steam 回调，一边等待异步结果。
fn wait<T>(client: &Client, rx: &Receiver<T>) -> Option<T> {
    let start = Instant::now();
    loop {
        client.run_callbacks();
        if let Ok(v) = rx.try_recv() {
            return Some(v);
        }
        if start.elapsed() > CALL_TIMEOUT {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 以本地 `subscribed_items()` 为准（权威、实时），详情分两步拿：
/// 1. 按“我的订阅列表”分页查询：能拿到订阅时间（按 ID 查询时这个字段是 0）
/// 2. 第 1 步没覆盖到的 ID 再按 ID 补查
///
/// 第 1 步走服务器，可能带缓存：多出来的（刚取消的）丢掉，缺的由第 2 步补上。
fn list(client: &Client) -> Result<Event, String> {
    let ugc = client.ugc();
    let local: HashSet<PublishedFileId> = ugc.subscribed_items(true).into_iter().collect();
    let total = local.len();
    emit(&Event::Progress { stage: Stage::Details, done: 0, total });

    let account = client.user().steam_id().account_id();
    let app = AppId(DOTA2_APP_ID);
    let mut guides: Vec<Guide> = Vec::with_capacity(total);
    let mut seen: HashSet<PublishedFileId> = HashSet::with_capacity(total);

    for page in 1..=MAX_USER_LIST_PAGES {
        let handle = ugc
            .query_user(
                account,
                UserList::Subscribed,
                UGCType::All,
                UserListOrder::SubscriptionDateDesc,
                AppIDs::Both { creator: app, consumer: app },
                page,
            )
            .map_err(|_| format!("订阅列表第 {page} 页：创建查询失败"))?;
        let items = run_query(client, handle).map_err(|e| format!("订阅列表第 {page} 页：{e}"))?;
        let returned = items.len();
        for g in items {
            let id = PublishedFileId(g.id);
            if local.contains(&id) && seen.insert(id) {
                guides.push(g);
            }
        }
        emit(&Event::Progress { stage: Stage::Details, done: guides.len(), total });
        if returned < QUERY_PAGE || seen.len() == total {
            break;
        }
    }

    let missing: Vec<PublishedFileId> = local.iter().copied().filter(|id| !seen.contains(id)).collect();
    for (i, chunk) in missing.chunks(QUERY_PAGE).enumerate() {
        let handle = ugc
            .query_items(chunk.to_vec())
            .map_err(|_| format!("补查第 {} 批：创建查询失败", i + 1))?;
        guides.extend(run_query(client, handle).map_err(|e| format!("补查第 {} 批：{e}", i + 1))?);
        emit(&Event::Progress { stage: Stage::Details, done: guides.len(), total });
    }

    fill_owner_names(client, &mut guides);
    Ok(Event::Guides { guides })
}

/// 获取作者昵称。Steam 对不在好友列表里的用户需要异步请求，
/// 拿不到的（超时、账号异常）留空，不影响其他功能。
fn fill_owner_names(client: &Client, guides: &mut [Guide]) {
    let friends = client.friends();
    let owners: HashSet<u64> = guides.iter().filter_map(|g| g.owner.parse().ok()).collect();
    let total = owners.len();

    let resolve = |id: u64| -> Option<String> {
        let name = friends.get_friend(SteamId::from_raw(id)).name();
        (!name.is_empty() && name != UNKNOWN_NAME).then_some(name)
    };

    let mut names: HashMap<u64, String> = HashMap::with_capacity(total);
    let mut pending: Vec<u64> = Vec::new();
    for &id in &owners {
        // 返回 false 表示本地已有缓存，可以直接读
        if friends.request_user_information(SteamId::from_raw(id), true) {
            pending.push(id);
        } else if let Some(name) = resolve(id) {
            names.insert(id, name);
        }
    }
    emit(&Event::Progress { stage: Stage::Names, done: names.len(), total });

    let start = Instant::now();
    let mut last_emit = names.len();
    while !pending.is_empty() && start.elapsed() < NAMES_TIMEOUT {
        client.run_callbacks();
        pending.retain(|&id| match resolve(id) {
            Some(name) => {
                names.insert(id, name);
                false
            }
            None => true,
        });
        if names.len() >= last_emit + 10 || pending.is_empty() {
            last_emit = names.len();
            emit(&Event::Progress { stage: Stage::Names, done: names.len(), total });
        }
        std::thread::sleep(Duration::from_millis(50));
    }

    for g in guides.iter_mut() {
        g.owner_name = g.owner.parse().ok().and_then(|id: u64| names.get(&id).cloned());
    }
}

/// 逐条取消（或重新订阅）。一次只处理一条，两条之间稍停一下；
/// 失败的自动重试，仍失败的记下原因，不中断后面的条目。
///
/// 这里只看 Steam 回调的结果。回调成功后本地订阅列表要过一会儿才刷新，
/// 所以是否真的生效由界面进程在全部做完后重新拉一次列表来核对。
fn batch(client: &Client, ids: &[u64], subscribe: bool) -> Event {
    let stage = if subscribe { Stage::Subscribe } else { Stage::Unsubscribe };
    let total = ids.len();
    emit(&Event::Progress { stage, done: 0, total });

    let mut results = Vec::with_capacity(total);
    for (i, &id) in ids.iter().enumerate() {
        let mut attempt = 1;
        let outcome = loop {
            match call_once(client, PublishedFileId(id), subscribe) {
                Ok(()) => break Ok(()),
                Err(e) if attempt > BATCH_RETRIES => break Err(e),
                Err(_) => {
                    // 退避：1 秒、2 秒……期间继续泵回调
                    pump_for(client, Duration::from_secs(attempt as u64));
                    attempt += 1;
                }
            }
        };
        results.push(ItemResult { id, ok: outcome.is_ok(), error: outcome.err() });
        emit(&Event::Progress { stage, done: i + 1, total });
        pump_for(client, BATCH_INTERVAL);
    }
    // 收尾：让最后几条的状态在本地落定，界面进程接着就会重新拉列表
    pump_for(client, Duration::from_secs(1));
    Event::Batch { results }
}

fn call_once(client: &Client, id: PublishedFileId, subscribe: bool) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let cb = move |r| {
        let _ = tx.send(r);
    };
    if subscribe {
        client.ugc().subscribe_item(id, cb);
    } else {
        client.ugc().unsubscribe_item(id, cb);
    }
    match wait(client, &rx) {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => Err(format!("Steam 返回错误：{e:?}")),
        None => Err("等待 Steam 响应超时".into()),
    }
}

fn pump_for(client: &Client, d: Duration) {
    let start = Instant::now();
    while start.elapsed() < d {
        client.run_callbacks();
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn run_query(client: &Client, handle: QueryHandle) -> Result<Vec<Guide>, String> {
    let (tx, rx) = mpsc::channel();
    handle.fetch(move |res| {
        let _ = tx.send(res.map(|r| r.iter().flatten().map(Guide::from).collect::<Vec<_>>()));
    });
    match wait(client, &rx) {
        Some(Ok(items)) => Ok(items),
        Some(Err(e)) => Err(format!("查询出错 {e:?}")),
        None => Err("查询超时".into()),
    }
}
