use jiff::Timestamp;
use rbatis::crud;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Student实体
///
/// 仅含自增主键 + 业务字段，用于 INSERT
#[derive(Clone, Debug, Serialize, Deserialize, Eq, Hash, PartialEq, TS)]
#[ts(export)]
pub struct Student {
    /// INSERT 时传 None 由 SQLite 自增
    /// UPDATE 时传 Some(id)
    pub id: Option<i64>,
    pub student_no: String,
    pub class_id: i64,
    pub name: String,
}

impl Student {
    pub fn new(student_no: &str, name: &str, class_id: i64) -> Self {
        Self {
            id: None,
            student_no: student_no.to_string(),
            name: name.to_string(),
            class_id,
        }
    }
}

/// Student表
///
/// 包含全部字段，用于 SELECT 返回给前端
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StudentTable {
    pub id: i64,
    pub student_no: String,
    pub class_id: i64,
    pub name: String,

    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub created_at: Timestamp,

    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub updated_at: Timestamp,

    #[serde(with = "crate::util::serde::bool_i64")]
    #[ts(type = "number")]
    pub is_deleted: bool,

    #[serde(with = "crate::util::serde::optional_timestamp_iso8601")]
    #[ts(type = "string | null")]
    pub deleted_at: Option<Timestamp>,
}

crud!(Student {}, "students");
crud!(StudentTable {}, "students");
