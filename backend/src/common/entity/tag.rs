use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 标签表
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TagTable {
    pub id: i64,
    pub name: String,
    pub color: String,

    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub created_at: jiff::Timestamp,
}

/// 学生标签表
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq, TS)]
#[ts(export)]
pub struct StudentsTagsTable {
    pub student_id: i64,
    pub tag_id: i64,
}
