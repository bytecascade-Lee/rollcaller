//! 日志可配项

use super::level::LogLevel;
use crate::logger::retention::RetentionPolicy;

/// 覆盖文件层级别的环境变量，取值见 [`LogLevel::parse`]
pub const FILE_LOG_LEVEL_ENV: &str = "ROLLCALLER_FILE_LOG_LEVEL";

/// 日志的全部可配项
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoggerPolicy {
    /// 文件层级别
    ///
    /// 注：控制台日志等级和遥测日志等级不允许用户配置
    pub level: LogLevel,
    /// 文本日志目录的回收策略
    ///
    /// 注：遥测目录固定按 [`RetentionPolicy::TELEMETRY`] 回收
    pub retention: RetentionPolicy,
}

impl Default for LoggerPolicy {
    fn default() -> Self {
        Self {
            level: LogLevel::default(),
            retention: RetentionPolicy::TEXT,
        }
    }
}

impl LoggerPolicy {
    /// 优先级：**环境变量 > 持久化配置 > 默认**
    pub fn resolve(persisted: Option<Self>) -> Self {
        Self::resolve_from(persisted, std::env::var(FILE_LOG_LEVEL_ENV).ok().as_deref())
    }

    /// [`Self::resolve`] 的纯函数部分，`env` 即环境变量原值
    fn resolve_from(persisted: Option<Self>, env: Option<&str>) -> Self {
        let base = persisted.unwrap_or_default();
        Self {
            // 环境变量只管级别：回收策略来自持久化配置，这里不得连带覆盖
            level: env.and_then(LogLevel::parse).unwrap_or(base.level),
            retention: base.retention,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 环境变量只覆盖级别；空值与乱码回落，不得把回收策略一起改掉
    #[test]
    fn env_overrides_level_only() {
        let persisted = LoggerPolicy {
            level: LogLevel::Warn,
            retention: RetentionPolicy::TELEMETRY,
        };

        let resolved = LoggerPolicy::resolve_from(Some(persisted), Some("debug"));
        assert_eq!(resolved.level, LogLevel::Debug);
        assert_eq!(resolved.retention, RetentionPolicy::TELEMETRY);

        for raw in [None, Some(""), Some("  "), Some("verbose")] {
            assert_eq!(
                LoggerPolicy::resolve_from(Some(persisted), raw).level,
                persisted.level,
                "raw={raw:?} 应回落到持久化配置"
            );
        }
        assert_eq!(LoggerPolicy::resolve_from(None, None), LoggerPolicy::default());
    }
}
