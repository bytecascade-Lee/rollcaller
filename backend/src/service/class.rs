use crate::common::entity::class::{ClassTable, DEFAULT_CLASS_ID};
use crate::repo::class;
use crate::util::color::ensure_hex_color;
use anyhow::{anyhow, bail};
use rbatis::RBatis;
use rbatis::executor::Executor;
use tracing::{debug, info};

/// 新建班级时自动配色的调色板；与前端 `ColorUtils.PRESET_COLORS` 保持同值
const PALETTE: [&str; 7] = ["#eb5050", "#f0a800", "#46c26f", "#00aed1", "#5865f5", "#c643e0", "#485970"];

/// 按序号轮换预设色
pub fn palette_color(index: usize) -> &'static str {
    PALETTE[index % PALETTE.len()]
}

/// 全部班级
pub async fn list(rb: &RBatis) -> anyhow::Result<Vec<ClassTable>> {
    Ok(class::select_all(rb).await?)
}

/// 校验班级可以被分配给学生：存在、且未归档
///
/// 归档班级不该再吸收新学生
pub async fn ensure_assignable(rb: &dyn Executor, id: i64) -> anyhow::Result<()> {
    match class::select_by_id(rb, id).await?.into_iter().next() {
        None => bail!("班级不存在"),
        Some(row) if row.is_archived => bail!("班级「{}」已归档，不能再分入学生", row.name),
        Some(_) => Ok(()),
    }
}

/// 新建班级
pub async fn create(rb: &RBatis, name: &str, color: &str) -> anyhow::Result<ClassTable> {
    let name = name.trim();
    if name.is_empty() {
        bail!("班级名称不能为空");
    }
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    if !class::select_by_name(&tx, name).await?.is_empty() {
        tx.rollback().await?;
        bail!("班级「{name}」已存在");
    }

    let result = class::insert(&tx, name, color).await?;
    let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入班级失败"))?;
    tx.commit().await?;
    debug!(id, name, color, "创建班级");

    read(rb, id).await
}

/// 改名 + 改色；默认班级不可修改
pub async fn update(rb: &RBatis, id: i64, name: &str, color: &str) -> anyhow::Result<ClassTable> {
    if id == DEFAULT_CLASS_ID {
        bail!("默认班级不能修改");
    }
    let name = name.trim();
    if name.is_empty() {
        bail!("班级名称不能为空");
    }
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    let Some(existing) = class::select_by_id(&tx, id).await?.into_iter().next() else {
        tx.rollback().await?;
        bail!("班级不存在");
    };
    if existing.is_archived {
        tx.rollback().await?;
        bail!("班级「{}」已归档，不能再修改", existing.name);
    }
    if let Some(conflict) = class::select_by_name(&tx, name).await?.into_iter().find(|row| row.id != id) {
        tx.rollback().await?;
        bail!("班级「{}」已存在", conflict.name);
    }
    let result = class::update(&tx, id, name, color).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("班级不存在");
    }
    tx.commit().await?;
    debug!(id, name, color, "更新班级");

    read(rb, id).await
}

/// 归档
pub async fn archive(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    if id == DEFAULT_CLASS_ID {
        bail!("默认班级不能归档");
    }

    let tx = rb.acquire_begin().await?;
    let Some(existing) = class::select_by_id(&tx, id).await?.into_iter().next() else {
        tx.rollback().await?;
        bail!("班级不存在");
    };
    if existing.is_archived {
        tx.rollback().await?;
        bail!("班级「{}」已归档", existing.name);
    }
    let active = class::count_active_students(&tx, id).await?;
    if active > 0 {
        tx.rollback().await?;
        bail!("该班还有 {active} 名学生，先分班再归档");
    }
    let result = class::archive(&tx, id).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("班级不存在");
    }
    tx.commit().await?;
    info!(id, "归档班级");
    Ok(())
}

/// 恢复归档班级
///
/// 归档班不占用名称，可能出现同名活跃班级；此时拒绝恢复，要求用户先处理现有班级，
/// 避免把两个独立班级按名称合并。
pub async fn restore(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    if id == DEFAULT_CLASS_ID {
        bail!("默认班级不能恢复");
    }

    let tx = rb.acquire_begin().await?;
    let Some(existing) = class::select_by_id(&tx, id).await?.into_iter().next() else {
        tx.rollback().await?;
        bail!("班级不存在");
    };
    if !existing.is_archived {
        tx.rollback().await?;
        bail!("班级「{}」未归档", existing.name);
    }
    if let Some(conflict) = class::select_by_name(&tx, &existing.name).await?.into_iter().next() {
        tx.rollback().await?;
        bail!("班级「{}」已存在，请先给现有班级改名或归档后再恢复", conflict.name);
    }

    let result = class::restore(&tx, id).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("班级不存在或未归档");
    }
    tx.commit().await?;
    info!(id, "恢复归档班级");
    Ok(())
}

/// 删除
pub async fn delete(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    if id == DEFAULT_CLASS_ID {
        bail!("默认班级不能删除");
    }

    let tx = rb.acquire_begin().await?;
    let records = class::count_records(&tx, id).await?;
    if records > 0 {
        tx.rollback().await?;
        bail!("该班已产生 {records} 条点名记录，不能删除；请改为归档");
    }
    let students = class::count_students(&tx, id).await?;
    if students > 0 {
        let deleted = class::count_deleted_students(&tx, id).await?;
        tx.rollback().await?;
        bail!("该班还有 {students} 名学生（其中已删除 {deleted} 名），先分班再删除");
    }
    let result = class::delete(&tx, id).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("班级不存在");
    }
    tx.commit().await?;
    info!(id, "删除班级");
    Ok(())
}

/// 回读单个班级
async fn read(rb: &RBatis, id: i64) -> anyhow::Result<ClassTable> {
    class::select_by_id(rb, id)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("通过 id[{id}] 查询班级失败"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::DEFAULT_CLASS_NAME;
    use crate::common::entity::student::Student;
    use crate::common::enums::student::StudentSingleCreateResult;
    use crate::database::pool::fixture;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_student(fx: &fixture::Fixture, student_no: &str) -> i64 {
        match run(crate::service::student::create(
            fx,
            Student::new(student_no, "张三", DEFAULT_CLASS_ID),
            None,
        ))
        .expect("种子学生应创建成功")
        {
            StudentSingleCreateResult::Insert(row) => row.id,
            other => panic!("种子学生应走 Insert，实际 {other:?}"),
        }
    }

    /// 全新库必须自带默认班级：id 0、哨兵名、展示名由 SQL 给出
    #[test]
    fn fresh_database_has_default_class() {
        let fx = fixture::setup();
        let rows = run(list(&fx)).expect("查询班级");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, DEFAULT_CLASS_ID);
        assert_eq!(rows[0].name, DEFAULT_CLASS_NAME);
        assert!(!rows[0].is_archived);
        assert!(rows[0].archived_at.is_none());
    }

    #[test]
    fn rejects_duplicate_name_ignoring_ascii_case() {
        let fx = fixture::setup();
        run(create(&fx, "Class 1", "#000000")).expect("首次创建应成功");
        let err = run(create(&fx, "class 1", "#000000")).expect_err("同名应被拒绝");
        assert!(err.to_string().contains("已存在"), "实际错误: {err}");
    }

    /// 默认班级：不能改名、改色、归档、恢复、删除
    #[test]
    fn default_class_is_fully_protected() {
        let fx = fixture::setup();

        let err = run(update(&fx, DEFAULT_CLASS_ID, "改名", "#ffffff")).expect_err("默认班级不能改名");
        assert!(err.to_string().contains("不能修改"), "实际错误: {err}");
        let err = run(update(&fx, DEFAULT_CLASS_ID, DEFAULT_CLASS_NAME, "#123456")).expect_err("默认班级不能改色");
        assert!(err.to_string().contains("不能修改"), "实际错误: {err}");
        assert!(run(archive(&fx, DEFAULT_CLASS_ID)).is_err());
        assert!(run(restore(&fx, DEFAULT_CLASS_ID)).is_err());
        assert!(run(delete(&fx, DEFAULT_CLASS_ID)).is_err());
    }

    /// 删除守卫：有学生拒绝、有记录拒绝、都没有才删得掉
    #[test]
    fn delete_requires_no_students_and_no_records() {
        let fx = fixture::setup();
        let with_student = run(create(&fx, "有学生的班", "#000000")).expect("建班");
        let student_id = seed_student(&fx, "2024001");
        run(crate::service::student::set_class(&fx, vec![student_id], with_student.id)).expect("分班");

        let err = run(delete(&fx, with_student.id)).expect_err("有学生应拒绝");
        assert!(err.to_string().contains("先分班再删除"), "实际错误: {err}");

        // 把学生移走后仍然删不掉：这条记录已经挂在班上了
        run(crate::service::student::set_class(&fx, vec![student_id], DEFAULT_CLASS_ID)).expect("移回默认班");
        let sql = format!(
            "INSERT INTO records (student_id, class_id, attendance_status, rollcall_at, session_id) \
             VALUES ({student_id}, {}, 2, '2000-01-01T00:00:00.000Z', 'session-x')",
            with_student.id
        );
        run(fx.exec(&sql, vec![])).expect("插入记录");
        let err = run(delete(&fx, with_student.id)).expect_err("有记录应拒绝");
        assert!(err.to_string().contains("请改为归档"), "实际错误: {err}");

        let empty = run(create(&fx, "空班", "#000000")).expect("建班");
        run(delete(&fx, empty.id)).expect("空班应可删除");
        assert!(run(read(&fx, empty.id)).is_err(), "删掉之后不该再查得到");
    }

    /// 归档：活跃学生挡住、软删除的学生不挡
    #[test]
    fn archive_is_blocked_by_active_students_only() {
        let fx = fixture::setup();
        let row = run(create(&fx, "高三(1)班", "#000000")).expect("建班");
        let student_id = seed_student(&fx, "2024001");
        run(crate::service::student::set_class(&fx, vec![student_id], row.id)).expect("分班");

        let err = run(archive(&fx, row.id)).expect_err("有活跃学生应拒绝");
        assert!(err.to_string().contains("先分班再归档"), "实际错误: {err}");

        run(crate::service::student::delete(&fx, vec![student_id])).expect("软删除学生");
        run(archive(&fx, row.id)).expect("只剩已删除学生时应可归档");
        let archived = run(read(&fx, row.id)).expect("查询班级");
        assert!(archived.is_archived);
        assert!(archived.archived_at.is_some(), "归档时触发器应写入 archived_at");
    }

    /// 归档班级不能再吸收学生
    #[test]
    fn archived_class_rejects_new_members() {
        let fx = fixture::setup();
        let row = run(create(&fx, "归档班", "#000000")).expect("建班");
        run(archive(&fx, row.id)).expect("无学生应可归档");

        let student_id = seed_student(&fx, "2024001");
        let err = run(crate::service::student::set_class(&fx, vec![student_id], row.id)).expect_err("应拒绝");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");
    }

    /// 归档后的班级只读：改名、改色、再次归档都该被拒绝
    #[test]
    fn archived_class_is_read_only() {
        let fx = fixture::setup();
        let row = run(create(&fx, "高三(2)班", "#000000")).expect("建班");
        run(archive(&fx, row.id)).expect("无学生应可归档");

        let err = run(update(&fx, row.id, "高三(2)班", "#ffffff")).expect_err("归档后不能改色");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");
        let err = run(update(&fx, row.id, "改名", "#000000")).expect_err("归档后不能改名");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");
        let err = run(archive(&fx, row.id)).expect_err("归档后不能再次归档");
        assert!(err.to_string().contains("已归档"), "实际错误: {err}");
    }

    /// 归档班级不再占用名字
    #[test]
    fn archived_class_releases_its_name() {
        let fx = fixture::setup();
        let old = run(create(&fx, "高三(1)班", "#000000")).expect("建班");
        run(archive(&fx, old.id)).expect("无学生应可归档");

        let fresh = run(create(&fx, "高三(1)班", "#000000")).expect("归档班的同名不该拦住新建");
        assert_ne!(fresh.id, old.id, "应是新班级，而不是复活归档班");
        assert!(!fresh.is_archived);

        // 归档的那个仍在列表里，只是不参与重名校验
        let rows = run(list(&fx)).expect("查询班级");
        assert_eq!(rows.iter().filter(|row| row.name == "高三(1)班").count(), 2);
        assert!(
            rows.iter()
                .find(|row| row.id == old.id)
                .expect("归档班应仍在列表里")
                .is_archived,
            "旧班应保持归档态"
        );
    }

    /// 恢复归档班级后，它重新回到活跃列表，并可继续吸收学生
    #[test]
    fn restore_archived_class_returns_to_active() {
        let fx = fixture::setup();
        let row = run(create(&fx, "高三(3)班", "#000000")).expect("建班");
        run(archive(&fx, row.id)).expect("无学生应可归档");

        run(restore(&fx, row.id)).expect("恢复应成功");
        let restored = run(read(&fx, row.id)).expect("查询班级");
        assert!(!restored.is_archived);
        assert!(restored.archived_at.is_none(), "恢复时触发器应清空 archived_at");

        let student_id = seed_student(&fx, "2024001");
        run(crate::service::student::set_class(&fx, vec![student_id], row.id)).expect("恢复后应可分班");
    }

    /// 只有归档班级能恢复；默认班级、活跃班级、不存在的 id 都应拒绝
    #[test]
    fn restore_requires_an_archived_class() {
        let fx = fixture::setup();
        let row = run(create(&fx, "高三(4)班", "#000000")).expect("建班");

        let err = run(restore(&fx, row.id)).expect_err("活跃班级不能恢复");
        assert!(err.to_string().contains("未归档"), "实际错误: {err}");

        let err = run(restore(&fx, 999_999)).expect_err("不存在的班级不能恢复");
        assert!(err.to_string().contains("不存在"), "实际错误: {err}");
    }

    /// 归档班释放了名称，恢复时若已有同名活跃班级，必须拒绝而不是合并
    #[test]
    fn restore_rejects_active_name_conflict() {
        let fx = fixture::setup();
        let old = run(create(&fx, "高三(5)班", "#000000")).expect("建旧班");
        run(archive(&fx, old.id)).expect("归档旧班");
        let fresh = run(create(&fx, "高三(5)班", "#000000")).expect("新建同名班");

        let err = run(restore(&fx, old.id)).expect_err("同名活跃班应挡住恢复");
        assert!(err.to_string().contains("已存在"), "实际错误: {err}");
        assert!(run(read(&fx, old.id)).expect("查询旧班").is_archived, "失败后旧班应保持归档");
        assert!(!run(read(&fx, fresh.id)).expect("查询新班").is_archived);

        // 释放名称后即可恢复，两个班级仍是两条独立记录
        run(archive(&fx, fresh.id)).expect("归档同名新班");
        run(restore(&fx, old.id)).expect("名称释放后应可恢复");
        assert!(!run(read(&fx, old.id)).expect("查询旧班").is_archived);
        assert!(run(read(&fx, fresh.id)).expect("查询新班").is_archived);
    }

    /// 换班时只同步「班级未知」的遗留记录，V50 之后写入的不动
    #[test]
    fn class_change_syncs_legacy_records_only() {
        let fx = fixture::setup();
        let target = run(create(&fx, "高一(3)班", "#000000")).expect("建班");
        let student_id = seed_student(&fx, "2024001");

        // 两条记录：一条早于分界线（遗留），一条晚于分界线（班级已知）
        let sql = format!(
            "INSERT INTO records (student_id, class_id, attendance_status, rollcall_at, session_id) VALUES \
             ({student_id}, 0, 2, '2000-01-01T00:00:00.000Z', 'legacy'), \
             ({student_id}, 0, 2, '2999-01-01T00:00:00.000Z', 'fresh')"
        );
        run(fx.exec(&sql, vec![])).expect("插入记录");

        run(crate::service::student::set_class(&fx, vec![student_id], target.id)).expect("分班");

        let legacy: i64 =
            run(fx.exec_decode("SELECT class_id FROM records WHERE session_id = 'legacy'", vec![])).expect("查询遗留记录");
        let fresh: i64 =
            run(fx.exec_decode("SELECT class_id FROM records WHERE session_id = 'fresh'", vec![])).expect("查询新记录");
        assert_eq!(legacy, target.id, "遗留记录应随首次分班落位");
        assert_eq!(fresh, DEFAULT_CLASS_ID, "分界线之后的记录不该被改写");
    }
}
