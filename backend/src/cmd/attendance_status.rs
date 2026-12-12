use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::attendance_status::AttendanceStatus;
use crate::database::pool;
use crate::service::attendance_status;

#[tauri::command]
pub async fn attendance_status_list() -> Result<Vec<AttendanceStatus>, String> {
    let _timer = IpcTimer::new("attendance_status_list");
    let rb = pool::database().await.map_err(|e| ipc_err("attendance_status_list", e))?;
    attendance_status::list(&rb)
        .await
        .map_err(|e| ipc_err("attendance_status_list", e))
}

#[tauri::command]
pub async fn attendance_status_create(name: String, color: String) -> Result<AttendanceStatus, String> {
    let _timer = IpcTimer::new("attendance_status_create");
    let rb = pool::database().await.map_err(|e| ipc_err("attendance_status_create", e))?;
    attendance_status::create(&rb, &name, &color)
        .await
        .map_err(|e| ipc_err("attendance_status_create", e))
}

#[tauri::command]
pub async fn attendance_status_update(id: i64, name: String, color: String) -> Result<AttendanceStatus, String> {
    let _timer = IpcTimer::new("attendance_status_update");
    let rb = pool::database().await.map_err(|e| ipc_err("attendance_status_update", e))?;
    attendance_status::update(&rb, id, &name, &color)
        .await
        .map_err(|e| ipc_err("attendance_status_update", e))
}

#[tauri::command]
pub async fn attendance_status_delete(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("attendance_status_delete");
    let rb = pool::database().await.map_err(|e| ipc_err("attendance_status_delete", e))?;
    attendance_status::delete(&rb, id)
        .await
        .map_err(|e| ipc_err("attendance_status_delete", e))
}

#[tauri::command]
pub async fn attendance_status_restore(id: i64) -> Result<(), String> {
    let _timer = IpcTimer::new("attendance_status_restore");
    let rb = pool::database().await.map_err(|e| ipc_err("attendance_status_restore", e))?;
    attendance_status::restore(&rb, id)
        .await
        .map_err(|e| ipc_err("attendance_status_restore", e))
}
