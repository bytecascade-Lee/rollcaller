use crate::common::entity::attendance_status::AttendanceStatus;
use crate::repo::attendance_status;
use crate::util::color::ensure_hex_color;
use anyhow::{anyhow, bail};
use rbatis::RBatis;
use tracing::{debug, info};

/// 内置兜底状态的 id，不允许改名、删除
const FALLBACK_ID: i64 = 0;

/// 全部出勤状态，含已删除（历史记录仍要能显示名字）；兜底状态不暴露给界面
pub async fn list(rb: &RBatis) -> anyhow::Result<Vec<AttendanceStatus>> {
    Ok(attendance_status::select_all(rb)
        .await?
        .into_iter()
        .filter(|row| row.id != FALLBACK_ID)
        .collect())
}

/// 新建状态，id 由数据库分配
pub async fn create(rb: &RBatis, name: &str, color: &str) -> anyhow::Result<AttendanceStatus> {
    let name = name.trim();
    if name.is_empty() {
        bail!("状态名称不能为空");
    }
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    if let Some(conflict) = attendance_status::select_by_name(&tx, name).await?.into_iter().next() {
        tx.rollback().await?;
        if conflict.is_deleted {
            bail!("状态「{name}」已删除，请先恢复");
        }
        bail!("状态「{}」已存在", conflict.name);
    }
    let result = attendance_status::insert(&tx, name, color).await?;
    let id = result.last_insert_id.as_i64().ok_or_else(|| anyhow!("插入出勤状态失败"))?;
    tx.commit().await?;
    debug!(id, name, color, "创建出勤状态");

    read(rb, id).await
}

/// 改名 + 改色
pub async fn update(rb: &RBatis, id: i64, name: &str, color: &str) -> anyhow::Result<AttendanceStatus> {
    if id == FALLBACK_ID {
        bail!("内置兜底状态不能修改");
    }
    let name = name.trim();
    if name.is_empty() {
        bail!("状态名称不能为空");
    }
    let color = ensure_hex_color(color)?;

    let tx = rb.acquire_begin().await?;
    let current = attendance_status::select_by_id(&tx, id).await?.into_iter().next();
    let Some(current) = current else {
        tx.rollback().await?;
        bail!("出勤状态不存在");
    };
    if current.is_deleted {
        tx.rollback().await?;
        bail!("出勤状态已删除，请先恢复");
    }
    if let Some(conflict) = attendance_status::select_by_name(&tx, name)
        .await?
        .into_iter()
        .find(|row| row.id != id)
    {
        tx.rollback().await?;
        if conflict.is_deleted {
            bail!("状态「{}」已删除，请先恢复", conflict.name);
        }
        bail!("状态「{}」已存在", conflict.name);
    }
    let result = attendance_status::update(&tx, id, name, color).await?;
    if result.rows_affected != 1 {
        tx.rollback().await?;
        bail!("出勤状态不存在");
    }
    tx.commit().await?;
    debug!(id, name, color, "更新出勤状态");

    read(rb, id).await
}

/// 软删除；历史记录仍通过外键引用它
pub async fn delete(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    if id == FALLBACK_ID {
        bail!("内置兜底状态不能删除");
    }
    let result = attendance_status::delete(rb, id).await?;
    if result.rows_affected != 1 {
        bail!("出勤状态不存在或已删除");
    }
    info!(id, "删除出勤状态");
    Ok(())
}

/// 恢复软删除的状态
pub async fn restore(rb: &RBatis, id: i64) -> anyhow::Result<()> {
    if id == FALLBACK_ID {
        bail!("内置兜底状态不能恢复");
    }
    let result = attendance_status::restore(rb, id).await?;
    if result.rows_affected != 1 {
        bail!("出勤状态不存在或未删除");
    }
    info!(id, "恢复出勤状态");
    Ok(())
}

async fn read(rb: &RBatis, id: i64) -> anyhow::Result<AttendanceStatus> {
    attendance_status::select_by_id(rb, id)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("通过 id[{id}] 查询出勤状态失败"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::pool::fixture;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    #[test]
    fn create_update_delete_restore() {
        let fx = fixture::setup();

        let created = run(create(&fx, "病假", "#eb5050")).expect("新建状态");
        assert_eq!(created.name, "病假");
        assert_eq!(created.color, "#eb5050");
        assert!(!created.is_deleted);

        let updated = run(update(&fx, created.id, "事假", "#5865f5")).expect("修改状态");
        assert_eq!(updated.name, "事假");
        assert_eq!(updated.color, "#5865f5");

        run(delete(&fx, created.id)).expect("软删除");
        assert!(
            run(update(&fx, created.id, "病假", "#eb5050")).is_err(),
            "删除后的状态不允许编辑"
        );
        assert!(
            run(create(&fx, "事假", "#eb5050")).is_err(),
            "同名状态删除后只能恢复，不能重新创建"
        );
        let deleted = run(list(&fx)).expect("查询状态");
        assert!(
            deleted.iter().any(|row| row.id == created.id && row.is_deleted),
            "删除后列表仍应保留该状态，供历史记录解析"
        );

        run(restore(&fx, created.id)).expect("恢复");
        let restored = run(list(&fx)).expect("查询状态");
        assert!(
            restored.iter().any(|row| row.id == created.id && !row.is_deleted),
            "恢复后状态应重新可用"
        );
    }

    #[test]
    fn builtin_fallback_cannot_be_changed() {
        let fx = fixture::setup();
        assert!(run(update(&fx, 0, "改名", "#ffffff")).is_err());
        assert!(run(delete(&fx, 0)).is_err());
        assert!(run(restore(&fx, 0)).is_err());
        assert!(
            run(list(&fx)).expect("查询状态").iter().all(|row| row.id != 0),
            "兜底状态不应对界面暴露"
        );
    }

    #[test]
    fn rejects_duplicate_and_blank_name() {
        let fx = fixture::setup();
        assert!(run(create(&fx, "  ", "#eb5050")).is_err());
        assert!(run(create(&fx, "缺勤", "#eb5050")).is_err());
    }
}
