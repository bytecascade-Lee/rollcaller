use crate::common::entity::tag::{StudentsTagsTable, TagTable};
use crate::database::tx;
use crate::repo::tag;
use crate::util::color::ensure_hex_color;
use crate::util::ids::unique;
use anyhow::{anyhow, bail};
use rbatis::RBatis;
use rbatis::executor::Executor;
use std::collections::HashSet;
use tracing::{debug, info};

/// 全部标签
pub async fn list(rb: &dyn Executor) -> anyhow::Result<Vec<TagTable>> {
    Ok(tag::select_all(rb).await?)
}

/// 校验一批标签全部存在
pub async fn ensure_exist(rb: &dyn Executor, ids: &[i64]) -> anyhow::Result<()> {
    let ids = unique(ids.iter().copied());
    if ids.is_empty() {
        return Ok(());
    }

    let found: HashSet<i64> = tag::select_by_ids(rb, ids.clone())
        .await?
        .into_iter()
        .map(|row| row.id)
        .collect();
    let missing: Vec<String> = ids.iter().filter(|id| !found.contains(id)).map(|id| id.to_string()).collect();
    if !missing.is_empty() {
        bail!("标签不存在或已被删除：{}", missing.join("、"));
    }
    Ok(())
}

/// 新建标签
pub async fn create(rb: &RBatis, name: &str, color: &str) -> anyhow::Result<TagTable> {
    let name = trimmed_name(name)?;
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    if !tag::select_by_name(&tx, name).await?.is_empty() {
        tx.rollback().await?;
        bail!("标签「{name}」已存在");
    }

    let result = tag::insert(&tx, name, color).await?;
    let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入标签失败"))?;
    tx.commit().await?;
    debug!(id, name, color, "创建标签");

    read(rb, id).await
}

/// 改名 + 改色
pub async fn update(rb: &RBatis, id: i64, name: &str, color: &str) -> anyhow::Result<TagTable> {
    let name = trimmed_name(name)?;
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    if let Some(conflict) = tag::select_by_name(&tx, name).await?.into_iter().find(|row| row.id != id) {
        tx.rollback().await?;
        bail!("标签「{}」已存在", conflict.name);
    }

    let result = tag::update(&tx, id, name, color).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("标签不存在");
    }
    tx.commit().await?;
    debug!(id, name, color, "更新标签");

    read(rb, id).await
}

/// 无守卫删除标签
pub async fn delete(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    let tx = rb.acquire_begin().await?;
    let result = tag::delete(&tx, id).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("标签不存在");
    }
    tx.commit().await?;
    info!(id, "删除标签");
    Ok(())
}

/// 全部活跃学生的标签边
pub async fn edges(rb: &dyn Executor) -> anyhow::Result<Vec<StudentsTagsTable>> {
    Ok(tag::select_student_tags(rb).await?)
}

/// 给一批学生加 / 去一批标签
///
/// 同一批里既加又减时先加后减，以「减」为准；
/// 两个列表都为空则只回读，不写入。
/// 返回受影响学生的标签边。
pub async fn apply(rb: &RBatis, ids: Vec<i64>, add: Vec<i64>, remove: Vec<i64>) -> anyhow::Result<Vec<StudentsTagsTable>> {
    let ids = unique(ids);
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let add = unique(add);
    let remove = unique(remove);

    if add.is_empty() && remove.is_empty() {
        return Ok(tag::select_student_tags_by_students(rb, ids).await?);
    }

    let (students, added, removed) = (ids.len(), add.len(), remove.len());
    let targets = ids.clone();
    tx::write(rb, move |tx| {
        Box::pin(async move {
            // 只校验新增的：摘掉一个不存在的标签本来就应该什么都不发生
            ensure_exist(tx, &add).await?;
            for tag_id in &add {
                tag::attach_tag(tx, targets.clone(), *tag_id).await?;
            }
            if !remove.is_empty() {
                tag::detach_tags(tx, targets.clone(), remove).await?;
            }
            anyhow::Ok(())
        })
    })
    .await?;

    info!(students, added, removed, "批量更新标签");
    Ok(tag::select_student_tags_by_students(rb, ids).await?)
}

/// 回读单个标签
async fn read(rb: &RBatis, id: i64) -> anyhow::Result<TagTable> {
    tag::select_by_id(rb, id)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("通过 id[{id}] 查询标签失败"))
}

/// 名称去空白后不得为空
fn trimmed_name(name: &str) -> anyhow::Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        bail!("标签名称不能为空");
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::DEFAULT_CLASS_ID;
    use crate::common::entity::student::Student;
    use crate::common::enums::student::StudentSingleCreateResult;
    use crate::database::pool::fixture;
    use crate::service::student as student_service;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_student(fx: &fixture::Fixture, student_no: &str) -> i64 {
        match run(student_service::create(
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

    fn seed_tag(fx: &fixture::Fixture, name: &str) -> TagTable {
        run(create(fx, name, "#000000")).expect("种子标签应创建成功")
    }

    #[test]
    fn rejects_duplicate_name_ignoring_ascii_case() {
        let fx = fixture::setup();
        seed_tag(&fx, "Tag 1");
        let err = run(create(&fx, "tag 1", "#000000")).expect_err("同名应被拒绝");
        assert!(err.to_string().contains("已存在"), "实际错误: {err}");
    }

    #[test]
    fn trims_name_and_rejects_blank() {
        let fx = fixture::setup();
        let row = run(create(&fx, "  纪律  ", "#000000")).expect("应创建成功");
        assert_eq!(row.name, "纪律");

        let err = run(create(&fx, "   ", "#000000")).expect_err("空名应被拒绝");
        assert!(err.to_string().contains("不能为空"), "实际错误: {err}");
    }

    #[test]
    fn update_rejects_other_tags_name() {
        let fx = fixture::setup();
        let first = seed_tag(&fx, "纪律");
        let second = seed_tag(&fx, "卫生");

        let err = run(update(&fx, second.id, "纪律", "#ffffff")).expect_err("撞名应被拒绝");
        assert!(err.to_string().contains("已存在"), "实际错误: {err}");

        let row = run(update(&fx, second.id, "卫生", "#123456")).expect("只改色应成功");
        assert_eq!(row.id, second.id);
        assert_eq!(row.color, "#123456");
        assert_ne!(row.id, first.id);
    }

    /// 删标签不需要守卫：关联关系由 CASCADE 一起走
    #[test]
    fn delete_removes_edges() {
        let fx = fixture::setup();
        let student_id = seed_student(&fx, "2024001");
        let row = seed_tag(&fx, "纪律");
        run(apply(&fx, vec![student_id], vec![row.id], vec![])).expect("加标签");

        run(delete(&fx, row.id)).expect("删除标签");
        assert!(run(list(&*fx)).expect("查询标签").is_empty());
        assert!(run(edges(&*fx)).expect("查询标签边").is_empty(), "CASCADE 应清掉关联");
    }

    #[test]
    fn apply_attaches_and_detaches() {
        let fx = fixture::setup();
        let first = seed_student(&fx, "2024001");
        let second = seed_student(&fx, "2024002");
        let discipline = seed_tag(&fx, "纪律");
        let hygiene = seed_tag(&fx, "卫生");

        let attached = run(apply(&fx, vec![first, second], vec![discipline.id, hygiene.id], vec![])).expect("加标签");
        assert_eq!(attached.len(), 4, "两人各两个标签");

        let detached = run(apply(&fx, vec![first], vec![], vec![hygiene.id])).expect("去标签");
        assert_eq!(
            detached,
            vec![StudentsTagsTable {
                student_id: first,
                tag_id: discipline.id,
            }],
            "只该剩下纪律"
        );
        assert_eq!(run(edges(&*fx)).expect("查询标签边").len(), 3);
    }

    /// 重复打同一个标签是幂等的：主键冲突不该变成错误
    #[test]
    fn apply_is_idempotent() {
        let fx = fixture::setup();
        let student_id = seed_student(&fx, "2024001");
        let row = seed_tag(&fx, "纪律");

        run(apply(&fx, vec![student_id], vec![row.id], vec![])).expect("第一次加标签");
        let again = run(apply(&fx, vec![student_id], vec![row.id], vec![])).expect("第二次加标签");
        assert_eq!(again.len(), 1);
    }

    #[test]
    fn apply_rejects_unknown_tag() {
        let fx = fixture::setup();
        let student_id = seed_student(&fx, "2024001");

        let err = run(apply(&fx, vec![student_id], vec![999], vec![])).expect_err("不存在的标签应被拒绝");
        assert!(err.to_string().contains("标签不存在"), "实际错误: {err}");
        assert!(run(edges(&*fx)).expect("查询标签边").is_empty(), "失败不该留下半批写入");
    }

    /// 软删除的学生不出现在边表里；恢复后标签原样回来
    #[test]
    fn edges_skip_deleted_students() {
        let fx = fixture::setup();
        let student_id = seed_student(&fx, "2024001");
        let row = seed_tag(&fx, "纪律");
        run(apply(&fx, vec![student_id], vec![row.id], vec![])).expect("加标签");

        run(student_service::delete(&fx, vec![student_id])).expect("软删除学生");
        assert!(run(edges(&*fx)).expect("查询标签边").is_empty(), "已删除学生不该返回标签");

        run(student_service::restore(&fx, vec![student_id], Vec::new())).expect("恢复学生");
        assert_eq!(run(edges(&*fx)).expect("查询标签边").len(), 1, "恢复后标签应原样回来");
    }
}
