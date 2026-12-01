//! 后端提示文字的语言：跟着界面走（中文 / 英文）。
//! 界面进程由前端调 `set_language` 设置；Steam 子进程从环境变量 `DGS_LANG` 读取，
//! 由 worker_client 启动子进程时传过去。

use std::sync::atomic::{AtomicBool, Ordering};

/// 传给 Steam 子进程的环境变量，值为 "en" 或 "zh"
pub const ENV: &str = "DGS_LANG";

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn is_en() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

pub fn set(lang: &str) {
    ENGLISH.store(lang == "en", Ordering::Relaxed);
}

pub fn code() -> &'static str {
    if is_en() { "en" } else { "zh" }
}

/// 子进程启动时调用
pub fn init_from_env() {
    if let Ok(v) = std::env::var(ENV) {
        set(&v);
    }
}

/// 按当前语言选一句，用法和 `format!` 一样：`tr!("读取失败：{e}", "Couldn't read: {e}")`
#[macro_export]
macro_rules! tr {
    ($zh:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::is_en() { format!($en $(, $arg)*) } else { format!($zh $(, $arg)*) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_language() {
        let n = 3;
        set("en");
        assert_eq!(crate::tr!("共 {n} 条", "{n} guides"), "3 guides");
        assert_eq!(code(), "en");
        set("zh");
        assert_eq!(crate::tr!("共 {} 条", "{} guides", n + 1), "共 4 条");
        assert_eq!(code(), "zh");
    }
}
