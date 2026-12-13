use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 默认班级的主键
pub const DEFAULT_CLASS_ID: i64 = 0;

/// 默认班级在库里的哨兵名
pub const DEFAULT_CLASS_NAME: &str = "DEFAULT";

/// 默认班级对用户展示的名字
pub const DEFAULT_CLASS_DISPLAY_NAME: &str = "默认班级";

/// 班级表
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClassTable {
    pub id: i64,
    pub name: String,
    pub color: String,

    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub created_at: jiff::Timestamp,

    #[serde(with = "crate::util::serde::bool_i64")]
    #[ts(type = "number")]
    pub is_archived: bool,

    #[serde(with = "crate::util::serde::optional_timestamp_iso8601")]
    #[ts(type = "string | null")]
    pub archived_at: Option<jiff::Timestamp>,
}
