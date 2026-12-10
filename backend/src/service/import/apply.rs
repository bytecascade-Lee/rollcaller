use crate::common::entity::class::DEFAULT_CLASS_ID;
use crate::common::entity::student::Student;
use crate::common::enums::import::{ImportOutcome, ImportPlan, PlanRow, RowAction};
use crate::repo::student;
use crate::service::student::{get_by_ids, get_by_student_nos};
use anyhow::anyhow;
use rbatis::RBatis;
use tracing::info;

/// 单事务按计划写入到数据库
pub async fn apply_plan(rb: &RBatis, plan: &ImportPlan) -> anyhow::Result<ImportOutcome> {
    if plan.has_blockers() {
        return Err(anyhow!("导入计划还有未处理的行，不能写入进数据库"));
    }

    let mut to_insert: Vec<Student> = Vec::new();
    let mut to_restore: Vec<i64> = Vec::new();
    let mut to_overwrite: Vec<(i64, String)> = Vec::new();

    for row in &plan.rows {
        match row.action {
            RowAction::Insert => to_insert.push(Student::new(&row.student_no, &row.name, DEFAULT_CLASS_ID)),
            RowAction::Restore => to_restore.push(existing_id(row)?),
            RowAction::Overwrite => to_overwrite.push((existing_id(row)?, row.name.clone())),
            _ => {}
        }
    }

    let overwrite_ids: Vec<i64> = to_overwrite.iter().map(|(id, _)| *id).collect();

    let tx = rb.acquire_begin().await?;
    if !to_insert.is_empty() {
        Student::insert_batch(&tx, &to_insert, to_insert.len() as u64).await?;
    }
    if !to_restore.is_empty() {
        student::restore(&tx, to_restore.clone()).await?;
    }
    if !to_overwrite.is_empty() {
        for (id, name) in &to_overwrite {
            student::update_name(&tx, *id, name).await?;
        }
        student::restore(&tx, overwrite_ids.clone()).await?;
    }
    tx.commit().await?;

    // 提交后走普通连接回读，拿到触发器自动补全的 updated_at
    let inserted = if to_insert.is_empty() {
        Vec::new()
    } else {
        let student_nos: Vec<String> = to_insert.iter().map(|student| student.student_no.clone()).collect();
        get_by_student_nos(rb, student_nos).await?
    };
    let restored = if to_restore.is_empty() {
        Vec::new()
    } else {
        get_by_ids(rb, to_restore.clone()).await?
    };
    let overwritten = if overwrite_ids.is_empty() {
        Vec::new()
    } else {
        get_by_ids(rb, overwrite_ids).await?
    };

    let skipped = count(plan, &[RowAction::Skip, RowAction::Retain]);
    let folded = count(plan, &[RowAction::Duplicate, RowAction::Rejected]);
    info!(
        inserted = inserted.len(),
        restored = restored.len(),
        overwritten = overwritten.len(),
        skipped,
        folded,
        "导入完成"
    );

    Ok(ImportOutcome {
        inserted,
        restored,
        overwritten,
    })
}

/// 恢复/覆写行在库中的主键
fn existing_id(row: &PlanRow) -> anyhow::Result<i64> {
    row.existing
        .as_ref()
        .map(|existing| existing.id)
        .ok_or_else(|| anyhow!("学号 {} 缺少库中记录", row.student_no))
}

fn count(plan: &ImportPlan, actions: &[RowAction]) -> usize {
    plan.rows.iter().filter(|row| actions.contains(&row.action)).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::enums::import::ImportChoices;
    use crate::common::enums::student::StudentSingleCreateResult;
    use crate::database::pool::fixture;
    use crate::service::import::classify::{SourceRow, build_plan};
    use crate::service::student as student_service;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_active(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        match run(student_service::create(
            fx,
            Student::new(student_no, name, DEFAULT_CLASS_ID),
            None,
        ))
        .expect("种子学生应创建成功")
        {
            StudentSingleCreateResult::Insert(row) => row.id,
            other => panic!("种子学生应走 Insert，实际 {other:?}"),
        }
    }

    fn seed_deleted(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        let id = seed_active(fx, student_no, name);
        run(student_service::delete(fx, vec![id])).expect("种子学生应删除成功");
        id
    }

    /// 新增 + 恢复 + 覆写三条路径同批落库，跳过与去重只计数
    #[test]
    fn applies_insert_restore_and_overwrite_in_one_batch() {
        let fx = fixture::setup();
        let restore_id = seed_deleted(&fx, "2024002", "张三");
        let overwrite_id = seed_deleted(&fx, "2024003", "老王");
        seed_active(&fx, "2024004", "李四");

        let rows = vec![
            SourceRow::new(2, "2024001", "新人"), // 库中没有 -> 新增
            SourceRow::new(3, "2024002", "张三"), // 已删除同名 -> 恢复
            SourceRow::new(4, "2024003", "王五"), // 已删除异名 -> 覆写
            SourceRow::new(5, "2024004", "李四"), // 活跃同名 -> 跳过
            SourceRow::new(6, "2024004", "李四"), // 文件内重复 -> 折叠
        ];
        let mut choices = ImportChoices::default();
        choices.overwrite.insert("2024003".to_string(), true);
        let existing = run(get_by_student_nos(
            &*fx,
            vec!["2024002".to_string(), "2024003".to_string(), "2024004".to_string()],
        ))
        .expect("查询库中学生");
        let plan = build_plan(&rows, &existing, &choices);
        assert!(!plan.has_blockers());

        let outcome = run(apply_plan(&fx, &plan)).expect("落库应成功");
        assert_eq!(outcome.inserted.len(), 1);
        assert_eq!(outcome.restored.len(), 1);
        assert_eq!(outcome.overwritten.len(), 1);
        assert_eq!(outcome.restored[0].id, restore_id);
        assert_eq!(outcome.overwritten[0].id, overwrite_id);
        assert_eq!(outcome.overwritten[0].name, "王五");

        // 全批落库后库里共 4 条活跃记录，且没有半批写入
        assert_eq!(run(student_service::get_all(&*fx)).expect("查询学生").len(), 4);
    }

    /// 计划里还有阻断项时不许落库
    #[test]
    fn refuses_blocked_plan() {
        let fx = fixture::setup();
        seed_active(&fx, "2024001", "张三");

        let rows = vec![SourceRow::new(2, "2024002", "李四"), SourceRow::new(3, "2024001", "王五")];
        let existing = run(get_by_student_nos(&*fx, vec!["2024001".to_string()])).expect("查询库中学生");
        let plan = build_plan(&rows, &existing, &ImportChoices::default());
        assert!(plan.has_blockers());

        assert!(run(apply_plan(&fx, &plan)).is_err());
        assert_eq!(
            run(student_service::get_all(&*fx)).expect("查询学生").len(),
            1,
            "一条都不该写进去"
        );
    }
}
