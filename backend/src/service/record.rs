use crate::common::entity::record::{Record, RollcallRecord};
use crate::database::tx;
use crate::repo::record;
use anyhow::{Context, anyhow, bail};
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

pub async fn get_by_student_nos(rb: &RBatis, student_nos: Vec<String>) -> anyhow::Result<Vec<RollcallRecord>> {
    Ok(record::select_by_student_nos(rb, student_nos).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::DEFAULT_CLASS_ID;
    use crate::common::entity::student::Student;
    use crate::common::enums::student::StudentSingleCreateResult;
    use crate::database::pool::fixture;
    use crate::service::student;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_student(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        match run(student::create(fx, Student::new(student_no, name, DEFAULT_CLASS_ID), None)).expect("种子学生应创建成功")
        {
            StudentSingleCreateResult::Insert(row) => row.id,
            other => panic!("种子学生应走 Insert，实际 {other:?}"),
        }
    }

    /// 建学生 + 一条点名记录，返回记录 id
    fn seed_record(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        let student_id = seed_student(fx, student_no, name);
        run(create(fx, Record::new(student_id, DEFAULT_CLASS_ID, "session-1")))
            .expect("种子记录应创建成功")
            .id
    }

    #[test]
    fn create_returns_joined_record() {
        let fx = fixture::setup();
        let student_id = seed_student(&fx, "2024001", "张三");

        let created = run(create(&fx, Record::new(student_id, DEFAULT_CLASS_ID, "session-1"))).expect("应创建成功");
        assert_eq!(created.student_id, student_id);
        assert_eq!(created.student_no, "2024001");
        assert_eq!(created.name, "张三", "回查必须走 JOIN，带上学生信息");
        assert_eq!(created.session_id, "session-1");
    }

    #[test]
    fn list_all_skips_records_of_deleted_students() {
        let fx = fixture::setup();
        let kept = seed_record(&fx, "2024001", "张三");
        let removed = seed_record(&fx, "2024002", "李四");

        let target = run(student::get_by_student_nos(&*fx, vec!["2024002".to_string()])).expect("查询学生");
        let deleted_id = target.into_iter().next().expect("应查到被删学生").id;
        run(student::delete(&fx, vec![deleted_id])).expect("软删除学生");

        let records = run(list_all(&fx)).expect("查询记录");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, kept);
        assert_ne!(records[0].id, removed);
    }

    /// 回归：同一 id 重复出现时 `IN` 只命中一次，去重前会被判成「有行没更新」
    #[test]
    fn update_accepts_duplicate_ids() {
        let fx = fixture::setup();
        let id = seed_record(&fx, "2024001", "张三");

        let updated = run(update(&fx, vec![id, id, id], 3, "迟到".to_string())).expect("重复 id 不应触发回滚");
        assert_eq!(updated.len(), 1);
        assert_eq!(updated[0].attendance_status, 3);
        assert_eq!(updated[0].remark.as_deref(), Some("迟到"));
    }

    #[test]
    fn update_rolls_back_when_any_id_missing() {
        let fx = fixture::setup();
        let id = seed_record(&fx, "2024001", "张三");

        let err = run(update(&fx, vec![id, 999_999], 3, "迟到".to_string())).expect_err("应整体回滚");
        assert!(err.to_string().contains("影响行不正确"), "实际错误: {err}");

        let records = run(list_all(&fx)).expect("查询记录");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].attendance_status, 1, "回滚后不应留下半更新");
        assert_eq!(records[0].remark.as_deref(), Some("develop-test"));
    }

    #[test]
    fn update_remark_leaves_status_untouched() {
        let fx = fixture::setup();
        let id = seed_record(&fx, "2024001", "张三");

        let updated = run(update_remark(&fx, vec![id], "请假".to_string())).expect("应更新成功");
        assert_eq!(updated[0].remark.as_deref(), Some("请假"));
        assert_eq!(updated[0].attendance_status, 1, "只改备注不应动到状态");
    }
}
