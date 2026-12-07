use crate::common::entity::student::Student;
use crate::common::entity::student::StudentTable;
use crate::common::enums::student::{StudentBatchCreateResult, StudentSingleCreateResult, StudentSingleUpdate};
use crate::repo::student;
use anyhow::anyhow;
use rbatis::RBatis;
use rbatis::executor::Executor;
use rbs::value;
use std::collections::HashMap;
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

/// 批量创建学生记录
///
/// 自动处理与已有数据的冲突、软删除恢复及姓名覆盖决策。
///
/// # 参数
///
/// * `rb` - 数据库连接池引用，用于开启事务及事务提交后的独立查询。
/// * `students` - 待创建的学生列表。每个学生的学号必须外部确保已去除不可见字符，函数内部不做去空格处理。
/// * `decisions` - 当遇到已删除但姓名不同的记录时，由调用方提供的决策映射：
///   - 键为学号 (`student_no`)，
///   - 值为 `true` 表示用新姓名覆盖并恢复该记录，
///   - 值为 `false` 表示丢弃该新记录，保留已删除状态不作任何操作。
///
/// # 执行
///
/// 1. **输入去重检查**
///    提取所有学号并排序，若发现重复学号，直接返回 `Repeat`，不接触数据库。
///
/// 2. **事务开始与数据库查询**
///    开启事务（可能会锁库），查询数据库中所有与给定学号匹配的学生记录（包括软删除记录）。
///
/// 3. **无冲突快速路径**
///    若数据库中不存在任何这些学号的记录，则在事务内批量插入全部学生，提交后再次查询这些记录并返回 `Insert`。
///
/// 4. **逐条分类处理**
///    对每个输入的学生，按已存在记录的状态分入五类：
///    - **新记录**（数据库中无此学号） → 待插入列表
///    - **活跃冲突**（数据库中有，且未被删除） → 冲突列表
///    - **自动恢复**（数据库中有，已删除，且姓名相同） → 待恢复列表
///    - **待决策**（数据库中有，已删除，但姓名不同） → 暂存待决策列表
///
/// 5. **冲突检查**
///    若存在任何活跃冲突，回滚事务并返回 `Conflict`。
///
/// 6. **决策解析**
///    遍历待决策项，查询 `decisions`：
///    - 若映射中无此学号 → 标记为需要决策
///    - 若值为 `true` → 标记为覆盖（更新姓名并恢复）
///    - 若值为 `false` → 丢弃
///
///    若存在任何需要决策的记录，回滚事务并返回 `NeedDecide`。
///
/// 7. **事务内写操作**
///    所有检查通过后，在同一事务内顺序执行：
///    - 批量插入待插入的学生
///    - 批量恢复待恢复的记录（仅将 `is_deleted` 置为 0）
///    - 依次处理覆盖项：先用新姓名更新数据库记录，再恢复该记录（置 `is_deleted` 为 0）
///
/// 8. **事务提交**
///    成功执行所有写操作后提交事务。
///
/// 9. **结果查询与返回**
///    事务结束后，使用非事务连接 `rb` 分别查询最终状态的新插入、已恢复及已覆盖记录，合并为 `Upsert` 结果返回。
///
/// # 返回
///
/// 返回 `anyhow::Result<StudentSingleCreate>`，其中 `StudentSingleCreate` 是状态枚举，携带 `StudentTable` 即操作后的学生数据。
///
/// 可能返回的枚举包括：
///
/// * [`StudentBatchCreateResult::Insert`] - 数据库中原本无任何冲突，全部为新记录直接插入成功。
/// * [`StudentBatchCreateResult::Upsert`] - 部分插入、部分恢复或部分覆盖，所有受影响的最新记录列表。
/// * [`StudentBatchCreateResult::DuplicateInput`] - 输入学生中存在重复的学号，操作未执行。
/// * [`StudentBatchCreateResult::DecisionRequired`] - 存在已删除但姓名不同的记录，且调用方未提供决策，需要进一步交互。
/// * [`StudentBatchCreateResult::Conflict`] - 存在活跃的未删除冲突记录，操作未执行。
/// * [`Err`] - 数据库操作或事务执行过程中发生意外错误。
///
/// # 事务
///
/// 整个数据库写操作被包裹在一个由 `rb.acquire_begin()` 开启的事务中。
/// - 任何非 `Upsert` 或 `Insert` 的返回路径（`Repeat`、`Conflict`、`NeedDecide`）以及数据库错误都会显式调用 `tx.rollback()`。
/// - 仅在成功写入全部数据后执行 `tx.commit()`。
/// - 返回 `Upsert` 时使用的查询走普通连接，因此能读取到刚提交的数据，同时不受事务隔离影响。
pub async fn batch_create(
    rb: &RBatis,
    students: Vec<Student>,
    decisions: HashMap<String, bool>,
) -> anyhow::Result<StudentBatchCreateResult> {
    //? 可能存在的bug：学号的首位包含空白字符

    // 空输入直接返回：既不必查库（`student_no IN ()` 是非法 SQL），
    // 也避免下面按 `len() - 1` 遍历时 usize 下溢。
    // 导入端不校验解析结果非空，只有表头的 Excel 会走到这里。
    if students.is_empty() {
        return Ok(StudentBatchCreateResult::Upsert(Vec::new()));
    }

    // 准备工作：提取学号
    let student_nos: Vec<String> = students.iter().map(|s| s.student_no.clone()).collect();

    // 检查学号是否有重复的
    let mut sorted = student_nos.clone();
    sorted.sort();
    let mut duplicates = Vec::new();
    let mut i = 0;
    while i + 1 < sorted.len() {
        if sorted[i] == sorted[i + 1] {
            duplicates.push(sorted[i].clone());
            // 跳过所有相同的元素
            while i + 1 < sorted.len() && sorted[i] == sorted[i + 1] {
                i += 1;
            }
        }
        i += 1;
    }
    if !duplicates.is_empty() {
        info!(count = duplicates.len(), "输入存在重复学号，批量创建未执行");
        return Ok(StudentBatchCreateResult::DuplicateInput(duplicates));
    }

    // 开启事务，锁库
    let tx = rb.acquire_begin().await?;

    // 查询所有与给定学号相同的学生
    let existing = StudentTable::select_by_map(&tx, value! {"student_no": &student_nos}).await?;

    // 如果没有冲突，直接全部插入
    if existing.is_empty() {
        Student::insert_batch(&tx, &students, students.len() as u64).await?;
        tx.commit().await?;
        info!(count = students.len(), "批量创建完成（全部新增）");
        let inserted_students = StudentTable::select_by_map(rb, value! {"student_no": student_nos}).await?;
        return Ok(StudentBatchCreateResult::Insert(inserted_students));
    }

    // 分类处理
    let mut to_insert = Vec::new();
    let mut to_restore = Vec::new();
    let mut to_override = Vec::new();
    let mut to_decide = Vec::new();
    let mut conflicts = Vec::new();
    //. 克隆一下，后面仍旧需要使用
    for student in students.clone() {
        match existing.iter().find(|s| s.student_no == student.student_no) {
            None => {
                to_insert.push(student);
            }
            Some(exist) => {
                if !exist.is_deleted {
                    // 活跃记录，冲突，只能放弃
                    conflicts.push(exist.clone())
                } else if student.name == exist.name {
                    // 已删除且姓名相同，自动恢复
                    to_restore.push(exist);
                } else {
                    // 已删除但姓名不同，需要决策覆盖
                    to_decide.push((student, exist.clone()));
                }
            }
        }
    }

    // 如果有冲突，直接返回
    if !conflicts.is_empty() {
        tx.rollback().await?;
        info!(count = conflicts.len(), "存在活跃记录，批量创建已中止");
        return Ok(StudentBatchCreateResult::Conflict(conflicts));
    }

    // 如果有未决策的，也返回
    let mut require_decide = Vec::new();
    let mut dropped = 0usize;
    for (student, st) in to_decide {
        match decisions.get(&st.student_no) {
            None => require_decide.push(st),
            Some(decision) => {
                if *decision {
                    to_override.push((student, st));
                } else {
                    // 用户选择保留原记录，不再恢复
                    dropped += 1;
                }
            }
        }
    }
    if !require_decide.is_empty() {
        tx.rollback().await?;
        info!(count = require_decide.len(), "存在待确认的覆写，批量创建已中止");
        return Ok(StudentBatchCreateResult::DecisionRequired(require_decide));
    }

    // 执行插入操作
    let inserted_student_nos: Vec<String> = to_insert.iter().map(|s| s.student_no.clone()).collect();
    if !to_insert.is_empty() {
        Student::insert_batch(&tx, &to_insert, to_insert.len() as u64).await?;
    }

    // 执行恢复操作
    let restored_ids: Vec<i64> = to_restore.iter().map(|s| s.id).collect();
    if !to_restore.is_empty() {
        student::restore(&tx, restored_ids.clone()).await?;
    }

    // 执行覆写事务
    let override_ids: Vec<i64> = to_override.iter().map(|(_, st)| st.id).collect();
    if !to_override.is_empty() {
        for (s, st) in to_override {
            student::update_name(&tx, st.id, &s.name).await?;
        }
        student::restore(&tx, override_ids.clone()).await?;
    }

    // 提交事务
    tx.commit().await?;

    let inserted_students = StudentTable::select_by_map(rb, value! {"student_no": inserted_student_nos}).await?;
    let restored_students = StudentTable::select_by_map(rb, value! {"id": restored_ids}).await?;
    let override_students = StudentTable::select_by_map(rb, value! {"id": override_ids}).await?;

    let mut result = Vec::with_capacity(inserted_students.len() + restored_students.len() + override_students.len());
    info!(
        inserted = inserted_students.len(),
        restored = restored_students.len(),
        overridden = override_students.len(),
        dropped,
        "批量创建完成"
    );
    result.extend(inserted_students);
    result.extend(restored_students);
    result.extend(override_students);

    Ok(StudentBatchCreateResult::Upsert(result))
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
        Student::update_by_map(&tx, &student, value! {"id": id}).await?;
        tx.commit().await?;
        debug!(id, student_no = %student.student_no, name = %student.name, "更新学生");
        Ok(StudentSingleUpdate::Update(
            StudentTable::select_by_map(rb, value! {"id": id})
                .await?
                .into_iter()
                .next()
                .unwrap(),
        ))
    }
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
pub async fn restore(rb: &RBatis, ids: Vec<i64>) -> anyhow::Result<()> {
    // 空选择会拼出非法的 `IN ()`
    if ids.is_empty() {
        return Ok(());
    }
    let count = ids.len();
    let tx = rb.acquire_begin().await?;
    student::restore(&tx, ids).await?;
    tx.commit().await?;
    info!(count, "恢复学生");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::enums::student::StudentBatchCreateResult;
    use crate::database::pool::fixture;

    /// 统一切到 tauri 的全局 runtime，理由见 `pool::fixture::setup`
    fn run<T>(future: impl std::future::Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_active(fx: &fixture::Fixture, student_no: &str, name: &str) -> i64 {
        match run(create(fx, Student::new(student_no, name), None)).expect("种子学生应创建成功") {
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
        match run(create(&fx, Student::new("2024001", "张三"), None)).expect("应创建成功") {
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

        match run(create(&fx, Student::new("2024001", "张三"), None)).expect("应恢复成功") {
            StudentSingleCreateResult::Restore(row) => {
                assert_eq!(row.id, id);
                assert!(!row.is_deleted);
            }
            other => panic!("期望 Restore，实际 {other:?}"),
        }
    }

    #[test]
    fn create_conflicts_when_name_differs_without_decision() {
        let fx = fixture::setup();
        let id = seed_deleted(&fx, "2024001", "张三");

        match run(create(&fx, Student::new("2024001", "李四"), None)).expect("应返回冲突而非报错") {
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

        match run(create(&fx, Student::new("2024001", "李四"), Some(true))).expect("应覆写成功") {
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

        match run(create(&fx, Student::new("2024001", "李四"), Some(false))).expect("应保留原记录") {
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

        match run(create(&fx, Student::new("2024001", "李四"), Some(true))).expect("应返回 ActiveExists") {
            StudentSingleCreateResult::ActiveExists(row) => {
                assert_eq!(row.id, id);
                assert!(!row.is_deleted);
            }
            other => panic!("期望 ActiveExists，实际 {other:?}"),
        }
    }

    /// 回归：空输入曾因 `len() - 1` 下溢 panic，导入只有表头的表就会踩到
    #[test]
    fn batch_create_accepts_empty_input() {
        let fx = fixture::setup();
        match run(batch_create(&fx, Vec::new(), HashMap::new())).expect("空输入不应报错") {
            StudentBatchCreateResult::Upsert(rows) => assert!(rows.is_empty()),
            other => panic!("期望空 Upsert，实际 {other:?}"),
        }
    }

    #[test]
    fn batch_create_reports_duplicate_input() {
        let fx = fixture::setup();
        let students = vec![Student::new("2024001", "张三"), Student::new("2024001", "张三")];

        match run(batch_create(&fx, students, HashMap::new())).expect("应返回重复而不报错") {
            StudentBatchCreateResult::DuplicateInput(nos) => assert_eq!(nos, vec!["2024001".to_string()]),
            other => panic!("期望 DuplicateInput，实际 {other:?}"),
        }
    }

    #[test]
    fn batch_create_inserts_when_no_conflict() {
        let fx = fixture::setup();
        let students = vec![Student::new("2024001", "张三"), Student::new("2024002", "李四")];

        match run(batch_create(&fx, students, HashMap::new())).expect("应全部插入") {
            StudentBatchCreateResult::Insert(rows) => {
                assert_eq!(rows.len(), 2);
                assert!(rows.iter().all(|row| !row.is_deleted));
            }
            other => panic!("期望 Insert，实际 {other:?}"),
        }
    }

    /// 同名自动恢复 + 异名按决策覆写，两条路径在同一次批量里
    #[test]
    fn batch_create_restores_and_overrides() {
        let fx = fixture::setup();
        seed_deleted(&fx, "2024001", "张三");
        seed_deleted(&fx, "2024002", "李四");

        let students = vec![Student::new("2024001", "张三"), Student::new("2024002", "王五")];
        let mut decisions = HashMap::new();
        decisions.insert("2024002".to_string(), true);

        match run(batch_create(&fx, students, decisions)).expect("应完成恢复与覆写") {
            StudentBatchCreateResult::Upsert(rows) => {
                assert_eq!(rows.len(), 2);
                let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
                assert!(names.contains(&"张三"));
                assert!(names.contains(&"王五"));
            }
            other => panic!("期望 Upsert，实际 {other:?}"),
        }
    }

    #[test]
    fn batch_create_conflicts_on_active_student() {
        let fx = fixture::setup();
        seed_active(&fx, "2024001", "张三");
        let students = vec![Student::new("2024001", "张三"), Student::new("2024002", "李四")];

        match run(batch_create(&fx, students, HashMap::new())).expect("应返回冲突") {
            StudentBatchCreateResult::Conflict(rows) => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].student_no, "2024001");
            }
            other => panic!("期望 Conflict，实际 {other:?}"),
        }

        // 冲突时整体回滚：同批里的新学号也不该被写入
        let all = run(get_all(&*fx)).expect("查询学生");
        assert_eq!(all.len(), 1, "冲突时不应写入任何新记录");
    }

    #[test]
    fn batch_create_requires_decision() {
        let fx = fixture::setup();
        seed_deleted(&fx, "2024001", "张三");

        match run(batch_create(&fx, vec![Student::new("2024001", "李四")], HashMap::new())).expect("应返回待决策") {
            StudentBatchCreateResult::DecisionRequired(rows) => {
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0].name, "张三");
            }
            other => panic!("期望 DecisionRequired，实际 {other:?}"),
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

        run(restore(&fx, vec![id])).expect("恢复应成功");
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

    /// 空选择不该拼出 `IN ()`
    #[test]
    fn restore_and_delete_accept_empty_ids() {
        let fx = fixture::setup();
        run(restore(&fx, Vec::new())).expect("空恢复不应报错");
        run(delete(&fx, Vec::new())).expect("空删除不应报错");
    }
}
