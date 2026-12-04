//! Steam 子进程：连接 Steam（appid 570）→ 执行一个请求 → 退出。
//!
//! 只在执行操作的这几秒到几分钟里占用 Steam。连接期间 Steam 会认为
//! Dota 2 正在运行，此时从 Steam 启动 Dota 2 会失败（已实测）。

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Read, Write};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use steamworks::{
    AppIDs, AppId, Client, FileType, PublishedFileId, QueryHandle, SteamId, UGCType, UserList,
    UserListOrder,
};

use crate::guide::Guide;
use crate::protocol::{Account, ErrorCode, Event, ItemResult, LINE_PREFIX, Request, Stage};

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
/// 连续这么多条（各自重试完）都失败就停止整批
const MAX_CONSECUTIVE_FAILURES: u32 = 3;
/// 批量操作里单条等待回调的上限；正常不到 1 秒
const ITEM_TIMEOUT: Duration = Duration::from_secs(15);
/// 做完后等本地订阅列表更新的上限。回调成功后约 1 秒才更新（见 docs/steamworks-notes.md）
const VERIFY_TIMEOUT: Duration = Duration::from_secs(5);

/// 界面进程不在了（退出、崩溃）时子进程的退出码
const EXIT_PARENT_GONE: i32 = 3;

fn emit(event: &Event) {
    let mut out = std::io::stdout().lock();
    let ok = writeln!(out, "{LINE_PREFIX}{}", serde_json::to_string(event).unwrap()).and_then(|_| out.flush());
    // 写不进去说明界面进程已经没了，继续做也没人收结果
    if ok.is_err() {
        std::process::exit(EXIT_PARENT_GONE);
    }
}

/// 界面进程在整个操作期间一直开着子进程的 stdin。它退出或崩溃时 stdin 读到结尾，
/// 子进程跟着退出，不会在没有窗口的情况下继续取消订阅（见 worker_client::call）。
fn exit_when_parent_gone() {
    std::thread::spawn(|| {
        let mut sink = Vec::new();
        let _ = std::io::stdin().lock().read_to_end(&mut sink);
        std::process::exit(EXIT_PARENT_GONE);
    });
}

/// 子进程入口，返回进程退出码。
pub fn run() -> i32 {
    crate::i18n::init_from_env();
    let mut line = String::new();
    if let Err(e) = std::io::stdin().lock().read_line(&mut line) {
        emit_error(crate::tr!("读取请求失败：{e}", "Couldn’t read the request: {e}"), None);
        return 1;
    }
    let request: Request = match serde_json::from_str(line.trim()) {
        Ok(r) => r,
        Err(e) => {
            emit_error(crate::tr!("请求格式错误：{e}", "Malformed request: {e}"), None);
            return 1;
        }
    };
    exit_when_parent_gone();

    // steam_api64.dll 编在 exe 里，第一次调用 Steam API 前先解压并加载
    if let Err(message) = crate::steam_dll::ensure_loaded() {
        emit_error(message, None);
        return 1;
    }

    let client = match Client::init_app(DOTA2_APP_ID) {
        Ok(c) => c,
        Err(e) => {
            emit_error(
                crate::tr!(
                    "连接 Steam 失败，请确认 Steam 客户端已登录并在运行（{e:?}）",
                    "Couldn’t connect to Steam. Make sure the Steam client is running and signed in ({e:?})"
                ),
                Some(ErrorCode::SteamUnavailable),
            );
            return 2;
        }
    };

    if !client.user().logged_on() {
        emit_error(
            crate::tr!(
                "Steam 客户端没有登录（或处于离线模式），请登录后再试",
                "Steam isn’t signed in (or is in offline mode). Sign in and try again."
            ),
            Some(ErrorCode::SteamSignedOut),
        );
        return 2;
    }

    let result = match request {
        Request::Ping => Ok(Event::Ready { account: current_account(&client) }),
        Request::List => list(&client),
        Request::Unsubscribe { ids, account } => {
            check_account(&client, account.as_deref()).map(|()| batch(&client, &ids, false))
        }
        Request::Subscribe { ids, account } => {
            check_account(&client, account.as_deref()).map(|()| batch(&client, &ids, true))
        }
    };
    match result {
        Ok(event) => {
            emit(&event);
            0
        }
        Err(message) => {
            emit_error(message, None);
            1
        }
    }
}

fn emit_error(message: String, code: Option<ErrorCode>) {
    emit(&Event::Error { message, code });
}

fn current_account(client: &Client) -> Account {
    Account {
        steam_id: client.user().steam_id().raw().to_string(),
        name: client.friends().name(),
    }
}

/// 列表属于另一个账号、或不知道属于哪个账号时拒绝执行，避免对着别的账号的订阅操作
fn check_account(client: &Client, expected: Option<&str>) -> Result<(), String> {
    let current = current_account(client);
    match expected {
        Some(id) if id == current.steam_id => Ok(()),
        Some(_) => Err(crate::tr!(
            "Steam 当前登录的账号是“{}”，与列表所属账号不一致。请先点击“刷新”，确认要操作的账号。",
            "Steam is signed in as “{}”, which isn’t the account this list belongs to. Click “Refresh” first and make sure it’s the right account.",
            current.name
        )),
        // 不知道列表属于哪个账号（比如旧版本留下的缓存）：不冒险操作，先刷新一次就有了
        None => Err(crate::tr!(
            "列表里没有账号信息，无法确认要操作的账号。请先点击“刷新”。",
            "The list doesn’t say which account it belongs to. Click “Refresh” first."
        )),
    }
}

/// 一边泵 Steam 回调，一边等待异步结果。
fn wait<T>(client: &Client, rx: &Receiver<T>) -> Option<T> {
    wait_up_to(client, rx, CALL_TIMEOUT)
}

fn wait_up_to<T>(client: &Client, rx: &Receiver<T>, timeout: Duration) -> Option<T> {
    let start = Instant::now();
    loop {
        client.run_callbacks();
        if let Ok(v) = rx.try_recv() {
            return Some(v);
        }
        if start.elapsed() > timeout {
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
///
/// Dota 2 的创意工坊订阅里不只有指南，还可能有游廊自定义游戏等：只列指南，其他类型直接跳过，
/// 也不当成“无法获取详情”。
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
            .map_err(|_| crate::tr!("订阅列表第 {page} 页：创建查询失败", "Subscription list page {page}: couldn’t create the query"))?;
        // returned 是 Steam 这一页返回的条数，包括查不到详情（已删除、被封）的；
        // items 只有查到详情的。用 returned 判断是不是最后一页，免得一条坏的让翻页提前停下
        let page_result =
            run_query(client, handle).map_err(|e| crate::tr!("订阅列表第 {page} 页：{e}", "Subscription list page {page}: {e}"))?;
        let returned = page_result.returned;
        page_result.collect_into(&local, &mut seen, &mut guides);
        emit(&Event::Progress { stage: Stage::Details, done: seen.len(), total });
        if returned < QUERY_PAGE || seen.len() == total {
            break;
        }
    }

    let missing: Vec<PublishedFileId> = local.iter().copied().filter(|id| !seen.contains(id)).collect();
    for (i, chunk) in missing.chunks(QUERY_PAGE).enumerate() {
        let handle = ugc
            .query_items(chunk.to_vec())
            .map_err(|_| crate::tr!("补查第 {} 批：创建查询失败", "Detail batch {}: couldn’t create the query", i + 1))?;
        run_query(client, handle)
            .map_err(|e| crate::tr!("补查第 {} 批：{e}", "Detail batch {}: {e}", i + 1))?
            .collect_into(&local, &mut seen, &mut guides);
        emit(&Event::Progress { stage: Stage::Details, done: seen.len(), total });
    }

    // 还是查不到详情的也列出来，这类指南最该清理
    guides.extend(local.iter().filter(|id| !seen.contains(id)).map(|id| Guide::unavailable(id.0)));

    fill_owner_names(client, &mut guides);
    Ok(Event::Guides { guides, account: current_account(client) })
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
/// 这里只看 Steam 回调的结果；是否真的生效，做完后由 [`settle`] 读本地订阅列表，
/// 交给界面进程核对。
fn batch(client: &Client, ids: &[u64], subscribe: bool) -> Event {
    let stage = if subscribe { Stage::Subscribe } else { Stage::Unsubscribe };
    let total = ids.len();
    emit(&Event::Progress { stage, done: 0, total });

    let mut results = Vec::with_capacity(total);
    let mut consecutive_failures = 0;
    let mut aborted: Option<String> = None;
    for (i, &id) in ids.iter().enumerate() {
        // Steam 中途退出或断网时，每条都会等到超时；尽早停下，剩下的标为未执行
        if !client.user().logged_on() {
            aborted = Some(crate::tr!("Steam 已断开或退出登录", "Steam disconnected or signed out"));
        } else if consecutive_failures >= MAX_CONSECUTIVE_FAILURES {
            aborted = Some(crate::tr!(
                "连续 {consecutive_failures} 条失败，可能是 Steam 或网络出了问题",
                "{consecutive_failures} failures in a row; Steam or the network may be having problems"
            ));
        }
        if let Some(reason) = &aborted {
            results.extend(ids[i..].iter().map(|&id| ItemResult {
                id,
                ok: false,
                error: Some(crate::tr!("未执行：{reason}，已停止", "Not run: {reason}; stopped")),
            }));
            emit(&Event::Progress { stage, done: total, total });
            break;
        }

        let mut attempt = 1;
        let outcome = loop {
            match call_once(client, PublishedFileId(id), subscribe) {
                Ok(()) => break Ok(()),
                // 等回调超时不重试：再等一遍多半还是超时，而且请求可能其实已经生效（做完后会核对）
                Err(CallError::Timeout) => break Err(CallError::Timeout.to_string()),
                Err(e) if attempt > BATCH_RETRIES => break Err(e.to_string()),
                Err(_) => {
                    // 退避：1 秒、2 秒……期间继续泵回调
                    pump_for(client, Duration::from_secs(attempt as u64));
                    attempt += 1;
                }
            }
        };
        consecutive_failures = if outcome.is_ok() { 0 } else { consecutive_failures + 1 };
        results.push(ItemResult { id, ok: outcome.is_ok(), error: outcome.err() });
        emit(&Event::Progress { stage, done: i + 1, total });
        pump_for(client, BATCH_INTERVAL);
    }
    let subscribed = settle(client, &results, subscribe);
    Event::Batch { results, aborted, subscribed }
}

/// 回调成功后，本地订阅列表（`subscribed_items()`）要过约 1 秒才更新。一边泵回调一边重读，
/// 等报成功的条目都在列表里体现出来（订阅的在、取消的不在），最多等 [`VERIFY_TIMEOUT`]。
/// 返回最后读到的全部订阅 ID。
///
/// 只读本地列表，不查服务器、不查作者名，所以很快；报失败的条目不等，
/// 它们如果其实已经生效，读到的列表里也会体现，界面进程核对时会纠正。
fn settle(client: &Client, results: &[ItemResult], subscribe: bool) -> Vec<u64> {
    let ugc = client.ugc();
    let expected = results.iter().filter(|r| r.ok).count();
    let start = Instant::now();
    let mut last_done = None;
    loop {
        client.run_callbacks();
        let present: HashSet<u64> = ugc.subscribed_items(true).into_iter().map(|id| id.0).collect();
        let done = results.iter().filter(|r| r.ok && present.contains(&r.id) == subscribe).count();
        if last_done != Some(done) {
            last_done = Some(done);
            emit(&Event::Progress { stage: Stage::Verify, done, total: expected });
        }
        if done == expected || start.elapsed() >= VERIFY_TIMEOUT {
            return present.into_iter().collect();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

enum CallError {
    /// Steam 回调报了错
    Steam(String),
    /// 等不到回调
    Timeout,
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CallError::Steam(e) => f.write_str(e),
            CallError::Timeout => f.write_str(&crate::tr!("等待 Steam 响应超时", "Timed out waiting for Steam")),
        }
    }
}

fn call_once(client: &Client, id: PublishedFileId, subscribe: bool) -> Result<(), CallError> {
    let (tx, rx) = mpsc::channel();
    let cb = move |r| {
        let _ = tx.send(r);
    };
    if subscribe {
        client.ugc().subscribe_item(id, cb);
    } else {
        client.ugc().unsubscribe_item(id, cb);
    }
    match wait_up_to(client, &rx, ITEM_TIMEOUT) {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => Err(CallError::Steam(crate::tr!("Steam 返回错误：{e:?}", "Steam returned an error: {e:?}"))),
        None => Err(CallError::Timeout),
    }
}

fn pump_for(client: &Client, d: Duration) {
    let start = Instant::now();
    while start.elapsed() < d {
        client.run_callbacks();
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// 只有这种类型是指南（已在真实账号上确认：订阅的指南都是这个类型）
fn is_guide(file_type: FileType) -> bool {
    file_type == FileType::IntegratedGuide
}

/// 一次查询的结果
struct QueryPage {
    /// 查到详情的指南
    guides: Vec<Guide>,
    /// 查到详情、但不是指南的（自定义游戏等）
    others: Vec<u64>,
    /// Steam 这次返回的总条数，含查不到详情的
    returned: usize,
}

impl QueryPage {
    /// 把本地订阅里有的收进来：指南放进 `guides`，其他类型只记为已见过（不列出、也不算查不到）
    fn collect_into(self, local: &HashSet<PublishedFileId>, seen: &mut HashSet<PublishedFileId>, guides: &mut Vec<Guide>) {
        for g in self.guides {
            let id = PublishedFileId(g.id);
            if local.contains(&id) && seen.insert(id) {
                guides.push(g);
            }
        }
        for id in self.others.into_iter().map(PublishedFileId) {
            if local.contains(&id) {
                seen.insert(id);
            }
        }
    }
}

fn run_query(client: &Client, handle: QueryHandle) -> Result<QueryPage, String> {
    let (tx, rx) = mpsc::channel();
    handle.fetch(move |res| {
        let _ = tx.send(res.map(|r| {
            let mut page = QueryPage { guides: Vec::new(), others: Vec::new(), returned: r.returned_results() as usize };
            for item in r.iter().flatten() {
                if is_guide(item.file_type) {
                    page.guides.push(Guide::from(item));
                } else {
                    page.others.push(item.published_file_id.0);
                }
            }
            page
        }));
    });
    match wait(client, &rx) {
        Some(Ok(items)) => Ok(items),
        Some(Err(e)) => Err(crate::tr!("查询出错 {e:?}", "Query failed: {e:?}")),
        None => Err(crate::tr!("查询超时", "Query timed out")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide(id: u64) -> Guide {
        Guide { title: format!("guide {id}"), ..Guide::unavailable(id) }
    }

    #[test]
    fn only_integrated_guides_count_as_guides() {
        assert!(is_guide(FileType::IntegratedGuide));
        for t in [FileType::Community, FileType::Game, FileType::WebGuide, FileType::Collection, FileType::GameManagedItem] {
            assert!(!is_guide(t));
        }
    }

    #[test]
    fn other_types_are_skipped_not_listed_as_unavailable() {
        let local: HashSet<PublishedFileId> = [1, 2, 3, 4].into_iter().map(PublishedFileId).collect();
        let mut seen = HashSet::new();
        let mut guides = Vec::new();
        // 1、2 是指南，3 是自定义游戏，4 查不到详情；9 不在本地订阅里（服务器缓存里刚取消的）
        QueryPage { guides: vec![guide(1), guide(2), guide(9)], others: vec![3], returned: 4 }
            .collect_into(&local, &mut seen, &mut guides);
        assert_eq!(guides.iter().map(|g| g.id).collect::<Vec<_>>(), vec![1, 2]);
        let mut missing: Vec<u64> = local.iter().filter(|id| !seen.contains(id)).map(|id| id.0).collect();
        missing.sort();
        assert_eq!(missing, vec![4]);
    }
}
