use crate::common::entity::record::{Record, RollcallRecord};
use crate::database::tx;
use crate::repo::record;
use anyhow::{anyhow, bail};
use rbatis::RBatis;
use std::collections::HashSet;
use tracing::{debug, info};

/// 按 id 去重并保持首次出现的顺序
///
/// `IN (...)` 对重复 id 只命中一次，若不去重会使得 `rows_affected` 校验出错。
fn unique(ids: Vec<i64>) -> Vec<i64> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.into_iter().filter(|id| seen.insert(*id)).collect()
}

/// 查询最近 100 条点名记录
pub async fn list_all(rb: &RBatis) -> anyhow::Result<Vec<RollcallRecord>> {
    Ok(record::select_all(rb).await?)
}

/// 创建点名记录
///
/// 插入与回查在同一事务内完成，回查失败时插入一并回滚。
pub async fn create(rb: &RBatis, record: Record) -> anyhow::Result<RollcallRecord> {
    let created = tx::write(rb, |tx| {
        Box::pin(async move {
            let result = Record::insert(tx, &record).await?;
            let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入失败"))?;
            let created = record::select_by_ids(tx, vec![id])
                .await?
                .into_iter()
                .next()
                .ok_or_else(|| anyhow!("通过id[{id}]查询失败"))?;
            anyhow::Ok(created)
        })
    })
    .await?;

    debug!(
        id = created.id,
        student_id = created.student_id,
        status = created.attendance_status,
        "创建点名记录"
    );
    Ok(created)
}

/// 批量更新的字段组合
enum Patch {
    /// 状态 + 备注
    All { attendance_status: i8, remark: String },
    /// 仅状态
    Status(i8),
    /// 仅备注
    Remark(String),
}

/// 批量更新的唯一具体实现
async fn apply_update(rb: &RBatis, ids: Vec<i64>, patch: Patch) -> anyhow::Result<Vec<RollcallRecord>> {
    let ids = unique(ids);
    let count = ids.len();

    // `patch` 的所有权要交给事务闭包，因此先提取日志信息
    let (kind, status, remark_len) = match &patch {
        Patch::All {
            attendance_status,
            remark,
        } => (
            "批量更新考勤状态和备注",
            Some(*attendance_status),
            Some(remark.chars().count()),
        ),
        Patch::Status(attendance_status) => ("批量更新考勤状态", Some(*attendance_status), None),
        Patch::Remark(remark) => ("批量更新备注", None, Some(remark.chars().count())),
    };

    let records = tx::write(rb, |tx| {
        Box::pin(async move {
            let result = match &patch {
                Patch::All {
                    attendance_status,
                    remark,
                } => record::update(tx, &ids, *attendance_status, remark).await?,
                Patch::Status(attendance_status) => record::update_attendance_status(tx, &ids, *attendance_status).await?,
                Patch::Remark(remark) => record::update_remark(tx, &ids, remark).await?,
            };
            if result.rows_affected != count as u64 {
                bail!("影响行不正确：应为{count}，实为{}，已回滚", result.rows_affected);
            }
            anyhow::Ok(record::select_by_ids(tx, ids).await?)
        })
    })
    .await?;

    let updated: Vec<i64> = records.iter().map(|item| item.id).collect();
    info!(count, ids = ?updated, status, length = remark_len, message = kind);
    Ok(records)
}

pub async fn update(
    rb: &RBatis,
    ids: Vec<i64>,
    attendance_status: i8,
    remark: String,
) -> anyhow::Result<Vec<RollcallRecord>> {
    apply_update(
        rb,
        ids,
        Patch::All {
            attendance_status,
            remark,
        },
    )
    .await
}

pub async fn update_attendance_status(
    rb: &RBatis,
    ids: Vec<i64>,
    attendance_status: i8,
) -> anyhow::Result<Vec<RollcallRecord>> {
    apply_update(rb, ids, Patch::Status(attendance_status)).await
}

pub async fn update_remark(rb: &RBatis, ids: Vec<i64>, remark: String) -> anyhow::Result<Vec<RollcallRecord>> {
    apply_update(rb, ids, Patch::Remark(remark)).await
}
