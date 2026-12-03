use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use steamworks::QueryResult;

/// 一条已订阅的指南。字段名按 camelCase 序列化给前端。
///
/// 派生字段（hero / language / patch / role）由 [`Guide::derive_fields`] 从标签和标题算出，
/// 读取旧版缓存时也会重新计算，所以加了 `#[serde(default)]`。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    pub id: u64,
    pub title: String,
    /// SteamID64 超过 JS 安全整数范围，用字符串传
    pub owner: String,
    /// 作者昵称；Steam 没返回时为空
    #[serde(default)]
    pub owner_name: Option<String>,
    pub tags: Vec<String>,
    /// 从标签里取出的英雄名
    #[serde(default)]
    pub hero: Option<String>,
    /// 从标签里取出的 Steam 语言代码，如 english / russian / schinese
    #[serde(default)]
    pub language: Option<String>,
    /// 从标题解析出的版本号，如 "7.42a"
    #[serde(default)]
    pub patch: Option<String>,
    /// 从标题前缀解析出的位置：能识别的统一成 core / support / offlane / roamer / jungle，
    /// 认不出的保留原文
    #[serde(default)]
    pub role: Option<String>,
    pub time_created: u32,
    pub time_updated: u32,
    pub time_subscribed: u32,
    pub upvotes: u32,
    pub downvotes: u32,
}

/// 所有指南都带的固定标签，不是英雄名
const HERO_BUILD_TAG: &str = "hero build";

/// Steam 的语言代码（API language codes）
const STEAM_LANGUAGES: &[&str] = &[
    "arabic", "brazilian", "bulgarian", "czech", "danish", "dutch", "english", "finnish",
    "french", "german", "greek", "hungarian", "indonesian", "italian", "japanese", "koreana",
    "latam", "norwegian", "polish", "portuguese", "romanian", "russian", "schinese", "spanish",
    "swedish", "tchinese", "thai", "turkish", "ukrainian", "vietnamese",
];

/// 游戏自动加的标题前缀：`7.42a (Offlane) ...`
static PREFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([67]\.\d{2}[a-z]?)\s*\(([^()]{1,30})\)").unwrap());
/// 没有标准前缀时，在标题任意位置找版本号：`7.37e ...`、`[7.05+]`、`... 7.00(full support)`
static ANY_PATCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|[^\d.])([67]\.\d{2}[a-z]?)(?:[^\d]|$)").unwrap());

/// 各语言的位置写法 → 统一的位置代码。来自对真实订阅数据的统计。
const ROLE_ALIASES: &[(&str, &[&str])] = &[
    ("core", &["core", "основа", "核心"]),
    ("support", &["support", "поддержка", "підтримка", "辅助", "apoyo"]),
    ("offlane", &["offlane", "оффлэйн", "劣单", "складна лінія", "solo lateral"]),
    ("roamer", &["roamer", "роумер", "游走"]),
    ("jungle", &["jungle", "лесник", "打野"]),
];

fn normalize_role(raw: &str) -> String {
    let raw = raw.trim();
    let lower = raw.to_lowercase();
    ROLE_ALIASES
        .iter()
        .find(|(_, aliases)| aliases.contains(&lower.as_str()))
        .map(|(code, _)| code.to_string())
        .unwrap_or_else(|| raw.to_string())
}

/// 从标题解析 (版本号, 位置)。
pub fn parse_title(title: &str) -> (Option<String>, Option<String>) {
    if let Some(c) = PREFIX.captures(title) {
        return (Some(c[1].to_string()), Some(normalize_role(&c[2])));
    }
    let patch = ANY_PATCH.captures(title).map(|c| c[1].to_string());
    (patch, None)
}

impl Guide {
    /// 根据标签和标题重新计算派生字段。
    pub fn derive_fields(&mut self) {
        self.language = self
            .tags
            .iter()
            .find(|t| STEAM_LANGUAGES.contains(&t.as_str()))
            .cloned();
        self.hero = self
            .tags
            .iter()
            .find(|t| t.as_str() != HERO_BUILD_TAG && !STEAM_LANGUAGES.contains(&t.as_str()))
            .cloned();
        (self.patch, self.role) = parse_title(&self.title);
    }
}

impl Guide {
    /// 订阅着、但 Steam 查不到详情的指南（作者删了、被封了等）。
    /// 标题留空，界面显示成“无法获取详情”，照样可以取消订阅。
    pub fn unavailable(id: u64) -> Self {
        Guide {
            id,
            title: String::new(),
            owner: String::new(),
            owner_name: None,
            tags: Vec::new(),
            hero: None,
            language: None,
            patch: None,
            role: None,
            time_created: 0,
            time_updated: 0,
            time_subscribed: 0,
            upvotes: 0,
            downvotes: 0,
        }
    }
}

impl From<QueryResult> for Guide {
    fn from(r: QueryResult) -> Self {
        let mut g = Guide {
            id: r.published_file_id.0,
            title: r.title,
            owner: r.owner.raw().to_string(),
            owner_name: None,
            tags: r.tags,
            hero: None,
            language: None,
            patch: None,
            role: None,
            time_created: r.time_created,
            time_updated: r.time_updated,
            time_subscribed: r.time_added_to_user_list,
            upvotes: r.num_upvotes,
            downvotes: r.num_downvotes,
        };
        g.derive_fields();
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(title: &str, patch: Option<&str>, role: Option<&str>) {
        let expected = (patch.map(String::from), role.map(String::from));
        assert_eq!(parse_title(title), expected, "标题：{title}");
    }

    #[test]
    fn standard_prefix() {
        check("7.42a (Offlane) MOUZ Guides | Ogre Magi", Some("7.42a"), Some("offlane"));
        check("7.32c (Поддержка) лучший лион", Some("7.32c"), Some("support"));
        check("7.41f (核心) 敌法", Some("7.41f"), Some("core"));
        check("7.40c (Support)  Mirana mid", Some("7.40c"), Some("support"));
        check("7.42 (Core) no letter", Some("7.42"), Some("core"));
        check("7.39e (Solo lateral) x", Some("7.39e"), Some("offlane"));
    }

    #[test]
    fn unknown_role_is_kept_raw() {
        check("7.41f (Лідер) x", Some("7.41f"), Some("Лідер"));
    }

    #[test]
    fn patch_without_prefix() {
        check("7.37e деревяный пенис", Some("7.37e"), None);
        check("[7.05+]Jungle Enigma", Some("7.05"), None);
        check("Cent abuse [7.06]", Some("7.06"), None);
        check("Standart bild cm 7.00(full support)", Some("7.00"), None);
        check("7.41f t.me/dyamorphi [MID]", Some("7.41f"), None);
    }

    #[test]
    fn no_patch() {
        check("owning", None, None);
        check("Убийца за 4.5 секунды", None, None);
        check("GreyShark.Lion", None, None);
        // 不是 Dota 版本号
        check("215.192 (x) y", None, None);
    }
}
