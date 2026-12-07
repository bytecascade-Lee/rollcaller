//! 日志级别

use serde::{Deserialize, Serialize};
use std::fmt;
use tracing::Level;
use tracing::metadata::LevelFilter;
use ts_rs::TS;

/// 日志级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// 追踪
    Trace,
    /// 调试
    Debug,
    /// 信息
    Info,
    /// 警告
    Warn,
    /// 错误
    Error,
    /// 关闭
    Off,
}

impl Default for LogLevel {
    fn default() -> Self {
        LogLevel::Info
    }
}

impl From<Level> for LogLevel {
    fn from(level: Level) -> Self {
        match level {
            Level::TRACE => Self::Trace,
            Level::DEBUG => Self::Debug,
            Level::INFO => Self::Info,
            Level::WARN => Self::Warn,
            Level::ERROR => Self::Error,
        }
    }
}

impl From<&Level> for LogLevel {
    fn from(level: &Level) -> Self {
        match *level {
            Level::TRACE => Self::Trace,
            Level::DEBUG => Self::Debug,
            Level::INFO => Self::Info,
            Level::WARN => Self::Warn,
            Level::ERROR => Self::Error,
        }
    }
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl LogLevel {
    /// 交给 `tracing` 的过滤器
    pub const fn filter(self) -> LevelFilter {
        match self {
            Self::Trace => LevelFilter::TRACE,
            Self::Debug => LevelFilter::DEBUG,
            Self::Info => LevelFilter::INFO,
            Self::Warn => LevelFilter::WARN,
            Self::Error => LevelFilter::ERROR,
            Self::Off => LevelFilter::OFF,
        }
    }

    /// 交给 `tracing` 的消息级别，`Off` 没有对应项
    pub const fn level(self) -> Option<Level> {
        match self {
            Self::Trace => Some(Level::TRACE),
            Self::Debug => Some(Level::DEBUG),
            Self::Info => Some(Level::INFO),
            Self::Warn => Some(Level::WARN),
            Self::Error => Some(Level::ERROR),
            Self::Off => None,
        }
    }

    /// 日志行里的级别名，`Warn` 写作 `WARNING`
    pub const fn name(self) -> &'static str {
        match self {
            Self::Trace => "TRACE",
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARNING",
            Self::Error => "ERROR",
            Self::Off => "OFF",
        }
    }

    /// 级别配色
    pub const fn color(self) -> &'static str {
        match self {
            Self::Trace => "\x1b[35m", // 紫
            Self::Debug => "\x1b[34m", // 蓝
            Self::Info => "\x1b[32m",  // 绿
            Self::Warn => "\x1b[33m",  // 黄
            Self::Error => "\x1b[31m", // 红
            Self::Off => "",
        }
    }

    /// 小写标识，与 serde 值、[`Display`](fmt::Display) 同源
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
            Self::Off => "off",
        }
    }

    /// 解析名称或 `0..5`，大小写不敏感；空值与乱码返回 `None`
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        match trimmed.to_ascii_lowercase().as_str() {
            "trace" | "5" => Some(Self::Trace),
            "debug" | "4" => Some(Self::Debug),
            "info" | "3" => Some(Self::Info),
            "warn" | "2" => Some(Self::Warn),
            "error" | "1" => Some(Self::Error),
            "off" | "0" => Some(Self::Off),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 名称与数字两种写法都要认，且大小写不敏感
    #[test]
    fn parsing_accepts_names_numbers_and_case() {
        assert_eq!(LogLevel::parse("Trace"), Some(LogLevel::Trace));
        assert_eq!(LogLevel::parse("debug"), Some(LogLevel::Debug));
        assert_eq!(LogLevel::parse("  INFO  "), Some(LogLevel::Info));
        assert_eq!(LogLevel::parse("off"), Some(LogLevel::Off));
        assert_eq!(LogLevel::parse("4"), Some(LogLevel::Debug));
        assert_eq!(LogLevel::parse("0"), Some(LogLevel::Off));
    }

    /// 空值与乱码均回退到 `None`，不得被当成某个级别
    #[test]
    fn parsing_rejects_empty_and_garbage() {
        assert_eq!(LogLevel::parse(""), None);
        assert_eq!(LogLevel::parse("   "), None);
        assert_eq!(LogLevel::parse("verbose"), None);
        assert_eq!(LogLevel::parse("99"), None);
    }

    /// 配置里读出来再写回去必须同值，否则设置界面会把用户的输入改掉
    #[test]
    fn display_round_trips_through_parse() {
        for level in [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
            LogLevel::Off,
        ] {
            assert_eq!(LogLevel::parse(&level.to_string()), Some(level));
        }
    }

    /// 交给前端的字面量必须与 `Display` / serde 同值，前后端才不会各说各话
    #[test]
    fn serde_matches_display() {
        for level in [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
            LogLevel::Off,
        ] {
            assert_eq!(
                serde_json::to_value(level).unwrap(),
                serde_json::Value::String(level.to_string())
            );
        }
    }

    /// 关掉的那一档只用于过滤，没有消息级别
    #[test]
    fn off_has_no_message_level() {
        assert_eq!(LogLevel::Off.level(), None);
        assert_eq!(LogLevel::Trace.filter(), LevelFilter::TRACE);
        assert_eq!(LogLevel::Info.level(), Some(Level::INFO));
        assert_eq!(LogLevel::default(), LogLevel::Info);
    }

    /// 转发事件时 `tracing` 给的级别要能转回来，名字与配色跟着走
    #[test]
    fn tracing_level_round_trips() {
        for level in [
            LogLevel::Trace,
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ] {
            let tracing_level = level.level().unwrap();
            assert_eq!(LogLevel::from(tracing_level), level);
        }
        assert_eq!(LogLevel::Warn.name(), "WARNING");
        assert_eq!(LogLevel::Error.color(), "\x1b[31m");
    }
}
