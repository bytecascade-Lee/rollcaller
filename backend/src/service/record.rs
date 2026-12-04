use crate::common::entity::record::{Record, RollcallRecord};
use crate::repo::record;
use anyhow::anyhow;
use rbatis::RBatis;
use tracing::{debug, info};

/// 查询最近 100 条点名记录（含学生姓名、学号）
pub async fn list_all(rb: &RBatis) -> anyhow::Result<Vec<RollcallRecord>> {
    // 纯读取：直接使用连接池执行，不开启事务
    Ok(record::select_all(rb).await?)
}

pub async fn create(rb: &RBatis, record: Record) -> anyhow::Result<RollcallRecord> {
    let result = Record::insert(rb, &record).await?;
    let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入失败"))?;
    debug!(
        id,
        student_id = record.student_id,
        status = record.attendance_status,
        "创建点名记录"
    );
    record::select_by_ids(rb, vec![id])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("通过id[{id}]查询失败"))
}

pub async fn update(
    rb: &RBatis,
    ids: Vec<i64>,
    attendance_status: i8,
    remark: String,
) -> anyhow::Result<Vec<RollcallRecord>> {
    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    let result = record::update(&tx, &ids, attendance_status, &remark).await?;
    if result.rows_affected != count as u64 {
        tx.rollback().await?;
        return Err(anyhow!("影响行不正确：应为{count}，实为{0}，已回滚", result.rows_affected));
    }
    tx.commit().await?;
    info!(count, status = attendance_status, "批量更新考勤（状态 + 备注）");
    Ok(record::select_by_ids(rb, ids).await?)
}

pub async fn update_attendance_status(
    rb: &RBatis,
    ids: Vec<i64>,
    attendance_status: i8,
) -> anyhow::Result<Vec<RollcallRecord>> {
    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    let result = record::update_attendance_status(&tx, &ids, attendance_status).await?;
    if result.rows_affected != count as u64 {
        tx.rollback().await?;
        return Err(anyhow!("影响行不正确：应为{count}，实为{0}，已回滚", result.rows_affected));
    }
    tx.commit().await?;
    info!(count, ?ids, status = attendance_status, "批量更新考勤状态");
    Ok(record::select_by_ids(rb, ids).await?)
}

pub async fn update_remark(rb: &RBatis, ids: Vec<i64>, remark: String) -> anyhow::Result<Vec<RollcallRecord>> {
    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    let result = record::update_remark(&tx, &ids, &remark).await?;
    if result.rows_affected != count as u64 {
        tx.rollback().await?;
        return Err(anyhow!("影响行不正确：应为{count}，实为{0}，已回滚", result.rows_affected));
    }
    tx.commit().await?;
    info!(count, ?ids, length = remark.chars().count(), "批量更新备注");
    Ok(record::select_by_ids(rb, ids).await?)
}
