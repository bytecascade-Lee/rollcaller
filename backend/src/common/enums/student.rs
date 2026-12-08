use crate::common::entity::student::StudentTable;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 学生单个创建操作的结果枚举。
///
/// 该枚举描述了针对单个学生记录执行创建操作时，系统根据数据库当前状态
/// 和调用方提供的决策参数，所给出的具体处理结果。
///
/// 每个变体都包含一个 [`StudentTable`] 对象，代表操作生效后数据库中的最终记录。
#[derive(Deserialize, Serialize, Debug, Clone, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum StudentSingleCreateResult {
    /// 数据库中无现存记录，新学生信息直接插入成功。
    ///
    /// 该变体表示目标学生在数据库中完全不存在，系统执行了纯插入操作，
    /// 并返回新插入的完整记录。
    Insert(StudentTable),

    /// 已删除记录内容与请求完全一致，已自动恢复。
    ///
    /// 该变体表示数据库中存在一条已被软删除的学生记录，且其所有业务字段
    /// 与本次请求完全一致。系统自动将其恢复为活跃状态，并返回恢复后的记录。
    Restore(StudentTable),

    /// 已删除记录内容与请求不一致，已使用新值覆盖。
    ///
    /// 该变体表示数据库中存在一条已被软删除的学生记录，但其业务字段与本次请求
    /// 不一致。调用方已明确允许覆盖，系统使用新数据覆盖原记录，并返回更新后的记录。
    Override(StudentTable),

    /// 已删除记录内容与请求不一致，已保留原值不变。
    ///
    /// 该变体表示数据库中存在一条已被软删除的学生记录，但其业务字段与本次请求
    /// 不一致。调用方已明确禁止覆盖，系统保留原记录不变（仍为软删除状态），
    /// 并返回该保留的原有记录。
    Retain(StudentTable),

    /// 存在活跃记录，操作被拒绝。
    ///
    /// 该变体表示数据库中存在一条状态为活跃（未删除）的学生记录，
    /// 为避免数据冲突，系统拒绝执行本次创建操作。调用方需先处理现有活跃记录，
    /// 例如将其删除或合并，方可重试。返回的 [`StudentTable`] 为当前活跃记录。
    ActiveExists(StudentTable),

    /// 已删除记录内容不一致，且调用方未明确传递决策，操作暂停。
    ///
    /// 该变体表示数据库中存在一条已被软删除的学生记录，其业务字段与本次请求
    /// 存在差异，且调用方未明确指示应覆盖还是保留。系统无法自主决定，
    /// 需调用方补充决策参数后重试。返回的 [`StudentTable`] 为现有已删除记录。
    Conflict(StudentTable),
}

#[derive(Deserialize, Serialize, Debug, Clone, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum StudentSingleUpdate {
    Update(StudentTable),
    Conflict(StudentTable),
}
