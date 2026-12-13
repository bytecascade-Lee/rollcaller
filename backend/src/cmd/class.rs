use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::class::ClassTable;
use crate::database::pool;
use crate::service::class;

/// 列出全部班级
#[tauri::command]
pub async fn class_list() -> Result<Vec<ClassTable>, String> {
    let _timer = IpcTimer::new("class_list");
    let rb = pool::database().await.map_err(|e| ipc_err("class_list", e))?;
    class::list(&rb).await.map_err(|e| ipc_err("class_list", e))
}

/// 新建班级
#[tauri::command]
pub async fn class_create(name: String, color: String) -> Result<ClassTable, String> {
    let _timer = IpcTimer::new("class_create");
    let rb = pool::database().await.map_err(|e| ipc_err("class_create", e))?;
    class::create(&rb, &name, &color)
        .await
        .map_err(|e| ipc_err("class_create", e))
}

/// 改名 + 改色；默认班级只允许改色
#[tauri::command]
pub async fn class_update(id: i64, name: String, color: String) -> Result<ClassTable, String> {
    let _timer = IpcTimer::new("class_update");
    let rb = pool::database().await.map_err(|e| ipc_err("class_update", e))?;
    class::update(&rb, id, &name, &color)
        .await
        .map_err(|e| ipc_err("class_update", e))
}

/// 归档
#[tauri::command]
pub async fn class_archive(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("class_archive");
    let rb = pool::database().await.map_err(|e| ipc_err("class_archive", e))?;
    class::archive(&rb, id).await.map_err(|e| ipc_err("class_archive", e))
}

/// 恢复归档班级
#[tauri::command]
pub async fn class_restore(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("class_restore");
    let rb = pool::database().await.map_err(|e| ipc_err("class_restore", e))?;
    class::restore(&rb, id).await.map_err(|e| ipc_err("class_restore", e))
}

/// 删除
#[tauri::command]
pub async fn class_delete(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("class_delete");
    let rb = pool::database().await.map_err(|e| ipc_err("class_delete", e))?;
    class::delete(&rb, id).await.map_err(|e| ipc_err("class_delete", e))
}
