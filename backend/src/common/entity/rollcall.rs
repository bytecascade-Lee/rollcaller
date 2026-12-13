use crate::common::entity::record::RollcallRecord;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 点名范围
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollcallScope {
    /// 已选班级；至少一个
    pub class_ids: Vec<i64>,
    /// 已选标签；空 = 不按标签过滤，非空 = AND（命中数 = 去重后个数）
    #[serde(default)]
    pub tag_ids: Vec<i64>,
}

/// 名册条目
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RosterEntry {
    pub id: i64,
    pub student_no: String,
    pub name: String,
    pub class_id: i64,
}

/// 范围名册 + 本次启动的已点进度
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RollcallRoster {
    pub entries: Vec<RosterEntry>,
    pub total: usize,
    /// 本次启动内从未被点到的人数；允许重复时只作展示
    pub remaining: usize,
}

/// 一次点名请求
///
/// `session_id` 由前端按批次生成，用于历史记录分组；已点名单不依赖它。
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DrawRequest {
    pub scope: RollcallScope,
    pub session_id: String,
    pub allow_repetition: bool,
    pub attendance_status: i64,
}

/// 点名结果
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "type", content = "data")]
pub enum DrawOutcome {
    /// 已写入记录；`remaining` 是本次落库后的剩余人数
    Picked { record: RollcallRecord, remaining: usize },
    /// 范围内所有人都点过；前端据此自动重置后重抽
    Exhausted { total: usize },
    /// 范围内一个人都没有
    Empty,
}
