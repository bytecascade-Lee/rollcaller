use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::tag::{StudentsTagsTable, TagTable};
use crate::database::pool;
use crate::service::tag;

/// 列出全部标签
#[tauri::command]
pub async fn tag_list() -> Result<Vec<TagTable>, String> {
    let _timer = IpcTimer::new("tag_list");
    let rb = pool::database().await.map_err(|e| ipc_err("tag_list", e))?;
    tag::list(&*rb).await.map_err(|e| ipc_err("tag_list", e))
}

/// 新建标签
#[tauri::command]
pub async fn tag_create(name: String, color: String) -> Result<TagTable, String> {
    let _timer = IpcTimer::new("tag_create");
    let rb = pool::database().await.map_err(|e| ipc_err("tag_create", e))?;
    tag::create(&rb, &name, &color).await.map_err(|e| ipc_err("tag_create", e))
}

/// 改名 + 改色
#[tauri::command]
pub async fn tag_update(id: i64, name: String, color: String) -> Result<TagTable, String> {
    let _timer = IpcTimer::new("tag_update");
    let rb = pool::database().await.map_err(|e| ipc_err("tag_update", e))?;
    tag::update(&rb, id, &name, &color)
        .await
        .map_err(|e| ipc_err("tag_update", e))
}

/// 删除标签
#[tauri::command]
pub async fn tag_delete(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("tag_delete");
    let rb = pool::database().await.map_err(|e| ipc_err("tag_delete", e))?;
    tag::delete(&rb, id).await.map_err(|e| ipc_err("tag_delete", e))
}

/// 全部活跃学生的标签边
#[tauri::command]
pub async fn student_tag_list() -> Result<Vec<StudentsTagsTable>, String> {
    let _timer = IpcTimer::new("student_tag_list");
    let rb = pool::database().await.map_err(|e| ipc_err("student_tag_list", e))?;
    tag::edges(&*rb).await.map_err(|e| ipc_err("student_tag_list", e))
}

/// 批量打 / 去标签，返回受影响学生的标签边
#[tauri::command]
pub async fn student_tag_apply(ids: Vec<i64>, add: Vec<i64>, remove: Vec<i64>) -> Result<Vec<StudentsTagsTable>, String> {
    let _timer = IpcTimer::new("student_tag_apply");
    let rb = pool::database().await.map_err(|e| ipc_err("student_tag_apply", e))?;
    tag::apply(&rb, ids, add, remove)
        .await
        .map_err(|e| ipc_err("student_tag_apply", e))
}
