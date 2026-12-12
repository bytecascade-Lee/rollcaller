use rbatis::crud;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 出勤状态表
///
/// 只保存一个颜色；徽标文字颜色由前端按底色亮度自动选择。
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttendanceStatus {
    pub id: i64,
    pub name: String,
    pub color: String,

    #[serde(with = "crate::util::serde::bool_i64")]
    #[ts(type = "number")]
    pub is_deleted: bool,

    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub created_at: jiff::Timestamp,

    #[serde(with = "crate::util::serde::optional_timestamp_iso8601")]
    #[ts(type = "string | null")]
    pub deleted_at: Option<jiff::Timestamp>,
}

crud!(AttendanceStatus {}, "attendance_statuses");
