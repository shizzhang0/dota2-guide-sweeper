use serde::{Deserialize, Serialize};
use steamworks::QueryResult;

/// 一条已订阅的指南。字段名按 camelCase 序列化给前端。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    pub id: u64,
    pub title: String,
    /// SteamID64 超过 JS 安全整数范围，用字符串传
    pub owner: String,
    pub tags: Vec<String>,
    /// 从标签里取出的英雄名
    pub hero: Option<String>,
    /// 从标签里取出的 Steam 语言代码，如 english / russian / schinese
    pub language: Option<String>,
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

impl From<QueryResult> for Guide {
    fn from(r: QueryResult) -> Self {
        let language = r
            .tags
            .iter()
            .find(|t| STEAM_LANGUAGES.contains(&t.as_str()))
            .cloned();
        let hero = r
            .tags
            .iter()
            .find(|t| t.as_str() != HERO_BUILD_TAG && !STEAM_LANGUAGES.contains(&t.as_str()))
            .cloned();
        Guide {
            id: r.published_file_id.0,
            title: r.title,
            owner: r.owner.raw().to_string(),
            tags: r.tags,
            hero,
            language,
            time_created: r.time_created,
            time_updated: r.time_updated,
            time_subscribed: r.time_added_to_user_list,
            upvotes: r.num_upvotes,
            downvotes: r.num_downvotes,
        }
    }
}
