use crate::common::entity::student::Student;
use crate::common::entity::student::StudentTable;
use crate::common::enums::student::{StudentSingleCreateResult, StudentSingleUpdate};
use crate::repo::class as class_repo;
use crate::repo::student;
use crate::service::class;
use anyhow::{anyhow, bail};
use rbatis::RBatis;
use rbatis::executor::Executor;
use rbs::value;
use std::collections::{HashMap, HashSet};
use tracing::{debug, info};

/// 创建单个学生
///
/// 该函数会先查询是否存在与给定学号相同记录，然后根据记录状态和用户决策执行不同操作
///
/// # 参数
///
/// * `rb` - 数据库连接池引用
/// * `student_no` - 学生学号
/// * `name` - 学生姓名
/// * `decision` - 用户对冲突处理的决策，`Some(true)` 表示允许覆写，`Some(false)` 表示禁止覆写，`None` 表示未明确决策
///
/// # 执行
///
/// * 插入新的
/// * 恢复已被删除的
/// * 覆写已删除的
/// * 保持已存在的
/// * 与活跃的产生冲突
/// * 与删除的产生冲突
///
/// # 返回
///
/// 返回 `anyhow::Result<StudentSingleCreate>`，其中 `StudentSingleCreate` 是状态枚举，携带 `StudentTable` 即操作后的学生数据。
///
/// 可能返回的状态枚举包括：
///
/// * [`StudentSingleCreateResult::Insert`] - 学号不存在，成功插入新学生记录
/// * [`StudentSingleCreateResult::Restore`] - 学号曾存在但已删除，且姓名相同，执行恢复操作
/// * [`StudentSingleCreateResult::Override`] - 学号曾存在且已删除，但姓名不同，用户同意覆写
/// * [`StudentSingleCreateResult::ActiveExists`] - 学号已存在且为活跃状态（未删除），操作中止
/// * [`StudentSingleCreateResult::Retain`] - 学号曾存在且已删除，但姓名不同，用户拒绝覆写，保留原记录
/// * [`StudentSingleCreateResult::Conflict`] - 学号曾存在且已删除，但姓名不同，用户未明确决策，操作中止
/// * [`Err`] - 数据库操作或事务执行过程中发生意外错误。
///
/// # 事务
///
/// 函数内部开启数据库事务，根据操作结果自动提交或回滚。
pub async fn create(rb: &RBatis, student: Student, decision: Option<bool>) -> anyhow::Result<StudentSingleCreateResult> {
    // 1. 开启事务，锁库
    let tx = rb.acquire_begin().await?;
    // 2. 查询所有与给定学号相同的学生（理论上长度为1）
    let all_matched = StudentTable::select_by_map(&tx, value! {"student_no": &student.student_no}).await?;
    let length = all_matched.len();
    if length > 1 {
        return Err(anyhow!("学号 {} 有多余一条记录！", length));
    }
    let matched_student = all_matched.into_iter().next();
    // 3. 解包 Option
    match matched_student {
        //* 3.1 存在该学号的学生
        Some(exist) => {
            //* 3.1.1 未删除
            if !exist.is_deleted {
                // 教师会看到"学号被占用"的提示，是"为什么加不进去"的唯一线索 ⇒ INFO
                info!(student_no = %exist.student_no, name = %exist.name, "学号已被活跃记录占用");
                tx.rollback().await?;
                return Ok(StudentSingleCreateResult::ActiveExists(exist.clone()));
            }
            //* 3.1.2 已删除且其他字段相同
            // 执行恢复
            if exist.name == student.name {
                move_out_of_archived_class(&tx, &exist, student.class_id).await?;
                student::restore(&tx, vec![exist.id]).await?;
                tx.commit().await?;
                debug!(id = exist.id, student_no = %student.student_no, "恢复已删除的学生");
                //~ 此处的查询可不必，只需要将exist的is_deleted设为false，deleted_at设为None即可
                let vec = StudentTable::select_by_map(rb, value! {"id": exist.id}).await?;
                return Ok(StudentSingleCreateResult::Restore(vec.into_iter().next().unwrap()));
            }
            //* 已删除但其他字段不同
            match decision {
                Some(decision) => {
                    if decision {
                        //* 3.1.3 用户同意覆写
                        student::update_name(&tx, exist.id, &student.name).await?;
                        move_out_of_archived_class(&tx, &exist, student.class_id).await?;
                        student::restore(&tx, vec![exist.id]).await?;
                        tx.commit().await?;
                        debug!(id = exist.id, student_no = %student.student_no, name = %student.name, "覆写并恢复已删除的学生");
                        //~ 此处的查询可不必，只需要将exist的name设为新值即可
                        let vec = StudentTable::select_by_map(rb, value! {"id": exist.id}).await?;
                        Ok(StudentSingleCreateResult::Override(vec.into_iter().next().unwrap()))
                    } else {
                        //* 3.1.4 用户禁止覆写
                        // 用户的显式决定，事后复盘要能回答"这条为什么没变"
                        info!(student_no = %student.student_no, name = %student.name, "用户拒绝覆写，保留原记录");
                        tx.rollback().await?;
                        Ok(StudentSingleCreateResult::Retain(exist.clone()))
                    }
                }
                //* 3.1.5 未明确传递是否覆写
                None => {
                    // 正常业务分支：要弹出冲突面板让教师决策，不是异常
                    info!(student_no = %student.student_no, name = %student.name, "已删除记录与新记录姓名不同，等待用户决策");
                    tx.rollback().await?;
                    Ok(StudentSingleCreateResult::Conflict(exist.clone()))
                }
            }
        }

        //* 3.2 不存在该学号的学生
        None => {
            // 先确认班级可分配
            class::ensure_assignable(&tx, student.class_id).await?;
            // 插入时自动忽略 id，新 id 通过 ExecResult.last_insert_id 获取（insert 不回填自增 id）
            // Deepseek v4 flash official-version
            // omp --resume 019fb824-b9cc-7000-8f16-4d2222d66cbc
            // 2026年7月31日21:10(Asia/Shanghai)
            let result = Student::insert(&tx, &student).await?;
            let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入失败"))?;
            tx.commit().await?;
            debug!(id, student_no = %student.student_no, name = %student.name, "创建学生");
            let vec = StudentTable::select_by_map(rb, value! {"id": id}).await?;
            Ok(StudentSingleCreateResult::Insert(vec.into_iter().next().unwrap()))
        }
    }
}

/// 自动恢复（添加同号学生）前，把归档班级改到本次选择的活跃班级
async fn move_out_of_archived_class(
    tx: &rbatis::RBatisTxExecutor,
    student: &StudentTable,
    target_class_id: i64,
) -> anyhow::Result<()> {
    let Some(origin) = class_repo::select_by_id(tx, student.class_id).await?.into_iter().next() else {
        bail!("学生「{}」的班级不存在，无法恢复", student.name);
    };
    if origin.is_archived {
        class::ensure_assignable(tx, target_class_id).await?;
        student::update_class(tx, vec![student.id], target_class_id).await?;
    }
    Ok(())
}

/// 查询所有学生，不包括已删除的
pub async fn get_all(rb: &dyn Executor) -> anyhow::Result<Vec<StudentTable>> {
    Ok(StudentTable::select_by_map(rb, value! {"is_deleted": 0}).await?)
}

/// 查询所有已删除的学生，按删除时间降序（最近删除的排在最前）
///
/// `deleted_at` 为 `None` 的是 V40 之前按整数纪元存时间的历史行，排在最后。
pub async fn get_deleted(rb: &dyn Executor) -> anyhow::Result<Vec<StudentTable>> {
    let mut rows = StudentTable::select_by_map(rb, value! {"is_deleted": 1}).await?;
    // ISO 8601 定宽，字符串序即时间序，`Option` 的序把 None 归到最小
    rows.sort_by_key(|s| std::cmp::Reverse(s.deleted_at));
    Ok(rows)
}

/// 按 ID 列表查询
pub async fn get_by_ids(rb: &dyn Executor, ids: Vec<i64>) -> anyhow::Result<Vec<StudentTable>> {
    Ok(StudentTable::select_by_map(rb, value! {"id": ids}).await?)
}

/// 按学号列表查询
pub async fn get_by_student_nos(rb: &dyn Executor, student_nos: Vec<String>) -> anyhow::Result<Vec<StudentTable>> {
    Ok(StudentTable::select_by_map(rb, value! {"student_no": student_nos}).await?)
}

/// 更新学生
pub async fn update(rb: &RBatis, student: Student) -> anyhow::Result<StudentSingleUpdate> {
    let id = student
        .id
        .ok_or_else(|| anyhow!("学号[{}]对应的id为空!", student.student_no))?;
    let tx = rb.acquire_begin().await?;
    let existing = StudentTable::select_by_map(&tx, value! {"student_no": &student.student_no}).await?;
    // UNIQUE的限制，导致Vec长度不会大于1
    if let Some(conflict) = existing.into_iter().next().filter(|matched| matched.id != id) {
        // 存在且id不同，表示有不同的id占用了该学号
        tx.rollback().await?;
        info!(student_no = %student.student_no, "学号被其它记录占用，更新中止");
        Ok(StudentSingleUpdate::Conflict(conflict))
    } else {
        class::ensure_assignable(&tx, student.class_id).await?;
        student::update(&tx, id, &student.student_no, student.class_id, &student.name).await?;
        tx.commit().await?;
        debug!(id, student_no = %student.student_no, name = %student.name, class_id = student.class_id, "更新学生");
        Ok(StudentSingleUpdate::Update(
            StudentTable::select_by_map(rb, value! {"id": id})
                .await?
                .into_iter()
                .next()
                .unwrap(),
        ))
    }
}

/// 批量分班
pub async fn set_class(rb: &RBatis, ids: Vec<i64>, class_id: i64) -> anyhow::Result<Vec<StudentTable>> {
    // 空选择会拼出非法的 `IN ()`
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    class::ensure_assignable(rb, class_id).await?;

    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    student::update_class(&tx, ids.clone(), class_id).await?;
    tx.commit().await?;
    info!(count, class_id, "批量分班");

    get_by_ids(rb, ids).await
}

/// 删除学生
pub async fn delete(rb: &RBatis, ids: Vec<i64>) -> anyhow::Result<()> {
    // 空选择会拼出非法的 `IN ()`
    if ids.is_empty() {
        return Ok(());
    }
    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    student::delete(&tx, ids).await?;
    tx.commit().await?;
    info!(count, "删除学生（软删除）");
    Ok(())
}

/// 恢复学生
///
/// 只把 `is_deleted` 置 0；`deleted_at` 由 `trg_students_after_update` 一并清空，
/// 且 `updated_at` 保持不动（触发器只在 `is_deleted` 未变时刷新它）。
///
/// `class_assignments` 为 `(student_id, class_id)`，用于原班级已归档的学生：
/// 先改班再恢复，避免恢复后仍留在归档班里。未提供改班的学生保持原班级。
pub async fn restore(rb: &RBatis, ids: Vec<i64>, class_assignments: Vec<(i64, i64)>) -> anyhow::Result<()> {
    // 空选择会拼出非法的 `IN ()`
    if ids.is_empty() {
        return Ok(());
    }

    let selected: HashSet<i64> = ids.iter().copied().collect();
    let mut assignments: HashMap<i64, i64> = HashMap::with_capacity(class_assignments.len());
    for (student_id, class_id) in class_assignments {
        if !selected.contains(&student_id) {
            bail!("恢复班级分配包含未选中的学生");
        }
        if assignments.insert(student_id, class_id).is_some() {
            bail!("学生 {student_id} 的恢复班级重复");
        }
    }

    let tx = rb.acquire_begin().await?;
    let students = get_by_ids(&tx, ids.clone()).await?;
    if students.len() != selected.len() {
        tx.rollback().await?;
        bail!("部分学生不存在，无法恢复");
    }

    let classes = class_repo::select_all(&tx).await?;
    let class_map: HashMap<i64, _> = classes.iter().map(|row| (row.id, row)).collect();
    for student in &students {
        let Some(origin) = class_map.get(&student.class_id) else {
            tx.rollback().await?;
            bail!("学生「{}」的班级不存在，无法恢复", student.name);
        };
        if origin.is_archived && !assignments.contains_key(&student.id) {
            tx.rollback().await?;
            bail!(
                "学生「{}」的原班级「{}」已归档，请先选择活跃班级再恢复",
                student.name,
                origin.name
            );
        }

        let target_id = assignments.get(&student.id).copied().unwrap_or(student.class_id);
        let Some(target) = class_map.get(&target_id) else {
            tx.rollback().await?;
            bail!("选择的班级不存在，无法恢复学生「{}」", student.name);
        };
        if target.is_archived {
            tx.rollback().await?;
            bail!("班级「{}」已归档，不能作为恢复后的班级", target.name);
        }
    }

    for (student_id, class_id) in &assignments {
        student::update_class(&tx, vec![*student_id], *class_id).await?;
    }
    student::restore(&tx, ids).await?;
    tx.commit().await?;
    info!(count = students.len(), moved = assignments.len(), "恢复学生");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::DEFAULT_CLASS_ID;
    use crate::database::pool::fixture;
    use crate::service::class as class_service;

    /// 统一切到 tauri 的全局 runtime，理由见 `pool::fixture::setup`
    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_active(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        seed_active_in_class(fx, student_no, name, DEFAULT_CLASS_ID)
    }

    fn seed_active_in_class(fx: &fixture::Fixture, student_no: &str, name: &str, class_id: i64) -> i64 {
        match run(create(fx, Student::new(student_no, name, class_id), None)).expect("种子学生应创建成功") {
            StudentSingleCreateResult::Insert(row) => row.id,
            other => panic!("种子学生应走 Insert，实际 {other:?}"),
        }
    }

    /// 造一条已软删除的记录
    fn seed_deleted(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        let id = seed_active(fx, student_no, name);
        run(delete(fx, vec![id])).expect("种子学生应删除成功");
        id
    }

    #[test]
    fn create_inserts_new_student() {
        let fx = fixture::setup();
        match run(create(&fx, Student::new("2024001", "张三", DEFAULT_CLASS_ID), None)).expect("应创建成功") {
            StudentSingleCreateResult::Insert(row) => {
                assert_eq!(row.student_no, "2024001");
                assert_eq!(row.name, "张三");
                assert!(!row.is_deleted);
            }
            other => panic!("期望 Insert，实际 {other:?}"),
        }
    }

    #[test]
    fn create_restores_deleted_with_same_name() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "张三", DEFAULT_CLASS_ID), None)).expect("应恢复成功") {
            StudentSingleCreateResult::Restore(row) => {
                assert_eq!(row.id, id);
                assert!(!row.is_deleted);
            }
            other => panic!("期望 Restore，实际 {other:?}"),
        }
    }

    /// 添加同号同名学生时，若原班级已归档，改用添加时选择的活跃班级
    #[test]
    fn create_restores_archived_student_into_selected_class() {
        let fx = fixture::setup();
        let archived = run(class_service::create(&fx, "高一(3)班", "#eb5050")).expect("创建班级");
        let id = seed_active_in_class(&fx, "2024001", "张三", archived.id);
        run(delete(&fx, vec![id])).expect("删除学生");
        run(class_service::archive(&fx, archived.id)).expect("归档只剩删除学生的班级");

        match run(create(&fx, Student::new("2024001", "张三", DEFAULT_CLASS_ID), None)).expect("应恢复成功") {
            StudentSingleCreateResult::Restore(row) => {
                assert_eq!(row.id, id);
                assert_eq!(row.class_id, DEFAULT_CLASS_ID);
                assert!(!row.is_deleted);
            }
            other => panic!("期望 Restore，实际 {other:?}"),
        }

        let row = run(get_by_ids(&*fx, vec![id]))
            .expect("查询学生")
            .into_iter()
            .next()
            .expect("学生仍在");
        assert_eq!(row.class_id, DEFAULT_CLASS_ID);
    }

    #[test]
    fn create_conflicts_when_name_differs_without_decision() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "李四", DEFAULT_CLASS_ID), None)).expect("应返回冲突而非报错")
        {
            StudentSingleCreateResult::Conflict(row) => {
                assert_eq!(row.id, id);
                assert_eq!(row.name, "张三", "冲突返回的应是库里那条已删除记录");
                assert!(row.is_deleted);
            }
            other => panic!("期望 Conflict，实际 {other:?}"),
        }
    }

    #[test]
    fn create_overrides_when_allowed() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "李四", DEFAULT_CLASS_ID), Some(true))).expect("应覆写成功") {
            StudentSingleCreateResult::Override(row) => {
                assert_eq!(row.id, id);
                assert_eq!(row.name, "李四");
                assert!(!row.is_deleted);
            }
            other => panic!("期望 Override，实际 {other:?}"),
        }
    }

    #[test]
    fn create_retains_when_denied() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "李四", DEFAULT_CLASS_ID), Some(false))).expect("应保留原记录")
        {
            StudentSingleCreateResult::Retain(row) => {
                assert_eq!(row.id, id);
                assert_eq!(row.name, "张三");
                assert!(row.is_deleted, "拒绝覆写后应仍处于删除态");
            }
            other => panic!("期望 Retain，实际 {other:?}"),
        }
    }

    /// 活跃冲突优先于覆写决策：传 `Some(true)` 也不该动到活跃记录
    #[test]
    fn create_rejects_active_duplicate() {
        let fx = fixture::setup();
        let id = seed_active(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "李四", DEFAULT_CLASS_ID), Some(true))).expect("应返回 ActiveExists")
        {
            StudentSingleCreateResult::ActiveExists(row) => {
                assert_eq!(row.id, id);
                assert!(!row.is_deleted);
            }
            other => panic!("期望 ActiveExists，实际 {other:?}"),
        }
    }

    /// 恢复入口的数据源：只给已删除的行，活跃行不得混入
    #[test]
    fn get_deleted_returns_only_deleted_students() {
        let fx = fixture::setup();
        let deleted_id = seed_deleted(&fx, "2024001", "张三");
        seed_active(&fx, "2024002", "李四");

        let rows = run(get_deleted(&*fx)).expect("查询已删除学生");
        assert_eq!(rows.len(), 1, "只应返回被删除的那一条");
        assert_eq!(rows[0].id, deleted_id);
        assert!(rows[0].is_deleted);
        assert!(rows[0].deleted_at.is_some(), "删除时触发器应写入 deleted_at");
    }

    /// 恢复的副作用全在触发器里：`deleted_at` 归 None，`is_deleted` 归 false
    #[test]
    fn restore_clears_deleted_at() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        run(restore(&fx, vec![id], Vec::new())).expect("恢复应成功");
        assert!(
            run(get_deleted(&*fx)).expect("查询已删除学生").is_empty(),
            "已恢复的不该再出现在删除列表"
        );

        let row = run(get_all(&*fx))
            .expect("查询活跃学生")
            .into_iter()
            .find(|s| s.id == id)
            .expect("恢复后应回到活跃列表");
        assert!(!row.is_deleted);
        assert!(row.deleted_at.is_none(), "恢复后 deleted_at 应被触发器清空");
    }

    /// 原班级已归档时，不提供改班目标就不能恢复
    #[test]
    fn restore_requires_active_class_for_archived_origin() {
        let fx = fixture::setup();
        let archived = run(class_service::create(&fx, "高一(3)班", "#eb5050")).expect("创建班级");
        let id = seed_active_in_class(&fx, "2024001", "张三", archived.id);
        run(delete(&fx, vec![id])).expect("删除学生");
        run(class_service::archive(&fx, archived.id)).expect("归档只剩删除学生的班级");

        let err = run(restore(&fx, vec![id], Vec::new())).expect_err("归档班级不能直接恢复");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");

        let row = run(get_by_ids(&*fx, vec![id]))
            .expect("查询学生")
            .into_iter()
            .next()
            .expect("学生仍在");
        assert!(row.is_deleted, "失败后应保持删除态");
        assert_eq!(row.class_id, archived.id, "失败后不应改班");
    }

    /// 原班级已归档时，先改到活跃班级再恢复
    #[test]
    fn restore_moves_archived_student_to_selected_class() {
        let fx = fixture::setup();
        let archived = run(class_service::create(&fx, "高一(3)班", "#eb5050")).expect("创建班级");
        let target = run(class_service::create(&fx, "高二(1)班", "#46c26f")).expect("创建目标班级");
        let id = seed_active_in_class(&fx, "2024001", "张三", archived.id);
        run(delete(&fx, vec![id])).expect("删除学生");
        run(class_service::archive(&fx, archived.id)).expect("归档只剩删除学生的班级");

        run(restore(&fx, vec![id], vec![(id, target.id)])).expect("改班并恢复应成功");

        let row = run(get_by_ids(&*fx, vec![id]))
            .expect("查询学生")
            .into_iter()
            .next()
            .expect("学生仍在");
        assert!(!row.is_deleted);
        assert_eq!(row.class_id, target.id);
    }

    /// 改班目标也必须是活跃班级
    #[test]
    fn restore_rejects_archived_target_class() {
        let fx = fixture::setup();
        let origin = run(class_service::create(&fx, "高一(3)班", "#eb5050")).expect("创建班级");
        let archived_target = run(class_service::create(&fx, "高一(4)班", "#f0a800")).expect("创建目标班级");
        let id = seed_active_in_class(&fx, "2024001", "张三", origin.id);
        run(delete(&fx, vec![id])).expect("删除学生");
        run(class_service::archive(&fx, origin.id)).expect("归档原班级");
        run(class_service::archive(&fx, archived_target.id)).expect("归档目标班级");

        let err = run(restore(&fx, vec![id], vec![(id, archived_target.id)])).expect_err("归档班级不能作为目标");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");
    }

    /// 空选择不该拼出 `IN ()`
    #[test]
    fn restore_and_delete_accept_empty_ids() {
        let fx = fixture::setup();
        run(restore(&fx, Vec::new(), Vec::new())).expect("空恢复不应报错");
        run(delete(&fx, Vec::new())).expect("空删除不应报错");
    }
}
