//! Dota 2 指南订阅验证程序（PoC）
//!
//! 用法：
//!   guide-poc list            列出所有订阅，统计类型/标签，保存 subscriptions.json
//!   guide-poc toggle <id>     对一条订阅先取消、再重新订阅，验证两个接口可用
//!
//! 运行前需要 Steam 客户端已登录并在运行。

use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde::Serialize;
use steamworks::{Client, PublishedFileId, QueryResult};

const DOTA2_APP_ID: u32 = 570;
/// CreateQueryUGCDetailsRequest 单次最多 50 条（kNumUGCResultsPerPage）
const QUERY_PAGE: usize = 50;
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Serialize)]
struct Guide {
    id: u64,
    title: String,
    owner: u64,
    file_type: String,
    tags: Vec<String>,
    time_created: u32,
    time_updated: u32,
    time_added_to_user_list: u32,
    upvotes: u32,
    downvotes: u32,
    url: String,
}

impl From<QueryResult> for Guide {
    fn from(r: QueryResult) -> Self {
        Guide {
            id: r.published_file_id.0,
            title: r.title,
            owner: r.owner.raw(),
            file_type: format!("{:?}", r.file_type),
            tags: r.tags,
            time_created: r.time_created,
            time_updated: r.time_updated,
            time_added_to_user_list: r.time_added_to_user_list,
            upvotes: r.num_upvotes,
            downvotes: r.num_downvotes,
            url: r.url,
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

fn is_subscribed(client: &Client, id: PublishedFileId) -> bool {
    client.ugc().subscribed_items(true).contains(&id)
}

fn fetch_details(client: &Client, ids: &[PublishedFileId]) -> Result<Vec<Guide>, String> {
    let mut out = Vec::with_capacity(ids.len());
    for (page, chunk) in ids.chunks(QUERY_PAGE).enumerate() {
        let (tx, rx) = mpsc::channel();
        client
            .ugc()
            .query_items(chunk.to_vec())
            .map_err(|_| format!("第 {} 页：创建查询失败", page + 1))?
            .fetch(move |res| {
                let _ = tx.send(res.map(|r| r.iter().flatten().collect::<Vec<_>>()));
            });
        match wait(client, &rx) {
            Some(Ok(items)) => out.extend(items.into_iter().map(Guide::from)),
            Some(Err(e)) => return Err(format!("第 {} 页：查询出错 {e:?}", page + 1)),
            None => return Err(format!("第 {} 页：查询超时", page + 1)),
        }
        eprintln!("  已查询 {}/{}", out.len(), ids.len());
    }
    Ok(out)
}

fn cmd_list(client: &Client) -> Result<(), String> {
    let ids = client.ugc().subscribed_items(true);
    println!("当前账号：{}", client.friends().name());
    println!("订阅总数：{}", ids.len());
    if ids.is_empty() {
        return Ok(());
    }

    let guides = fetch_details(client, &ids)?;
    println!("拿到详情：{} 条", guides.len());

    let mut by_type: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_tag: BTreeMap<&str, usize> = BTreeMap::new();
    for g in &guides {
        *by_type.entry(&g.file_type).or_default() += 1;
        for t in &g.tags {
            *by_tag.entry(t).or_default() += 1;
        }
    }
    println!("\n== 按类型 ==");
    for (t, n) in &by_type {
        println!("  {t:<20} {n}");
    }
    let mut tags: Vec<_> = by_tag.into_iter().collect();
    tags.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\n== 标签 Top 30（共 {} 种）==", tags.len());
    for (t, n) in tags.iter().take(30) {
        println!("  {t:<30} {n}");
    }

    println!("\n== 前 20 条 ==");
    for g in guides.iter().take(20) {
        println!(
            "  {:<12} [{}] {}  tags={:?}",
            g.id, g.file_type, g.title, g.tags
        );
    }

    let path = "subscriptions.json";
    let json = serde_json::to_string_pretty(&guides).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())?;
    println!("\n完整列表已保存到 {path}");
    Ok(())
}

fn cmd_toggle(client: &Client, id: u64) -> Result<(), String> {
    let id = PublishedFileId(id);
    let ugc = client.ugc();
    let url = format!("https://steamcommunity.com/sharedfiles/filedetails/?id={}", id.0);

    if !is_subscribed(client, id) {
        return Err(format!("{} 不在订阅列表里，换一个 id", id.0));
    }
    println!("目标：{url}");

    println!("1) 取消订阅...");
    let (tx, rx) = mpsc::channel();
    ugc.unsubscribe_item(id, move |r| {
        let _ = tx.send(r);
    });
    match wait(client, &rx) {
        Some(Ok(())) => println!("   回调成功，仍在订阅列表中：{}", is_subscribed(client, id)),
        Some(Err(e)) => return Err(format!("取消订阅失败：{e:?}")),
        None => return Err("取消订阅超时".into()),
    }

    std::thread::sleep(Duration::from_secs(1));

    println!("2) 重新订阅...");
    let (tx, rx) = mpsc::channel();
    ugc.subscribe_item(id, move |r| {
        let _ = tx.send(r);
    });
    match wait(client, &rx) {
        Some(Ok(())) => println!("   回调成功，仍在订阅列表中：{}", is_subscribed(client, id)),
        Some(Err(e)) => {
            return Err(format!("重新订阅失败：{e:?}\n请手动打开 {url} 重新订阅"));
        }
        None => return Err(format!("重新订阅超时，请手动打开 {url} 确认")),
    }
    Ok(())
}

fn cmd_state(client: &Client, id: u64) -> Result<(), String> {
    let id = PublishedFileId(id);
    println!(
        "{}: 在订阅列表中={}  item_state={:?}  订阅总数={}",
        id.0,
        is_subscribed(client, id),
        client.ugc().item_state(id),
        client.ugc().subscribed_items(true).len()
    );
    Ok(())
}

fn cmd_single(client: &Client, id: u64, subscribe: bool) -> Result<(), String> {
    let id = PublishedFileId(id);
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
        Some(Ok(())) => println!("{} 回调成功", if subscribe { "订阅" } else { "取消订阅" }),
        Some(Err(e)) => return Err(format!("失败：{e:?}")),
        None => return Err("超时".into()),
    }
    // 多泵一会儿回调，看本进程内列表是否刷新
    for i in 1..=5 {
        std::thread::sleep(Duration::from_secs(1));
        client.run_callbacks();
        println!(
            "  +{i}s 在订阅列表中={}  item_state={:?}",
            is_subscribed(client, id),
            client.ugc().item_state(id)
        );
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "用法：guide-poc list | toggle <id> | state <id> | unsub <id> | sub <id>";

    let client = match Client::init_app(DOTA2_APP_ID) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Steam 初始化失败：{e:?}\n确认 Steam 客户端已登录并在运行。");
            std::process::exit(2);
        }
    };

    let id: Option<u64> = args.get(1).and_then(|s| s.parse().ok());
    let result = match (args.first().map(String::as_str), id) {
        (Some("list"), _) => cmd_list(&client),
        (Some("toggle"), Some(id)) => cmd_toggle(&client, id),
        (Some("state"), Some(id)) => cmd_state(&client, id),
        (Some("unsub"), Some(id)) => cmd_single(&client, id, false),
        (Some("sub"), Some(id)) => cmd_single(&client, id, true),
        // 占着 Steam API N 秒，用来测试这期间能否启动 Dota 2
        (Some("hold"), Some(secs)) => {
            for i in 0..secs {
                client.run_callbacks();
                if i % 10 == 0 {
                    println!("holding {i}/{secs}s");
                }
                std::thread::sleep(Duration::from_secs(1));
            }
            Ok(())
        }
        _ => Err(usage.into()),
    };

    if let Err(e) = result {
        eprintln!("错误：{e}");
        std::process::exit(1);
    }
}
