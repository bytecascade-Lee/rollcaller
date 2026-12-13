use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::student::{Student, StudentTable};
use crate::common::enums::student::{StudentSingleCreateResult, StudentSingleUpdate};
use crate::database::pool;
use crate::service::student;
use serde::Deserialize;

/// 列出所有活跃学生
#[tauri::command]
pub async fn student_list() -> Result<Vec<StudentTable>, String> {
    let _timer = IpcTimer::new("student_list");
    let rb = pool::database().await.map_err(|e| ipc_err("student_list", e))?;
    student::get_all(&*rb).await.map_err(|e| ipc_err("student_list", e))
}

/// 列出所有已删除的学生，按删除时间倒序
#[tauri::command]
pub async fn student_list_deleted() -> Result<Vec<StudentTable>, String> {
    let _timer = IpcTimer::new("student_list_deleted");
    let rb = pool::database().await.map_err(|e| ipc_err("student_list_deleted", e))?;
    student::get_deleted(&*rb)
        .await
        .map_err(|e| ipc_err("student_list_deleted", e))
}

/// 创建单个学生
///
/// 返回 `StudentSingleCreateResult`，前端根据 `type` 字段处理不同状态：
/// - `Insert` / `Restore` / `Override` / `Retain` → 写入成功
/// - `ActiveExists` → 前端展示学号被占用的学生信息
/// - `Conflict` → 前端展示已删除记录与新记录的差异
#[tauri::command]
pub async fn student_single_create(student: Student, overwrite: Option<bool>) -> Result<StudentSingleCreateResult, String> {
    let _timer = IpcTimer::new("student_single_create");
    let rb = pool::database().await.map_err(|e| ipc_err("student_single_create", e))?;
    student::create(&rb, student, overwrite)
        .await
        .map_err(|e| ipc_err("student_single_create", e))
}

/// 更新学生信息
///
/// 若新学号与另一活跃学生冲突，返回错误。
#[tauri::command]
pub async fn student_single_update(student: Student) -> Result<StudentSingleUpdate, String> {
    let _timer = IpcTimer::new("student_single_update");
    let rb = pool::database().await.map_err(|e| ipc_err("student_single_update", e))?;
    student::update(&rb, student)
        .await
        .map_err(|e| ipc_err("student_single_update", e))
}

/// 删除学生（软删除）
#[tauri::command]
pub async fn student_batch_delete(ids: Vec<i64>) -> Result<(), String> {
    let _timer = IpcTimer::new("student_batch_delete");
    let rb = pool::database().await.map_err(|e| ipc_err("student_batch_delete", e))?;
    student::delete(&rb, ids)
        .await
        .map_err(|e| ipc_err("student_batch_delete", e))
}

/// 恢复学生的同时改班；只对原班级已归档的学生传 `class_assignments`
#[derive(Debug, Deserialize)]
pub struct StudentClassAssignment {
    pub student_id: i64,
    pub class_id: i64,
}

/// 恢复学生
#[tauri::command]
pub async fn student_batch_restore(
    ids: Vec<i64>,
    class_assignments: Option<Vec<StudentClassAssignment>>,
) -> Result<(), String> {
    let _timer = IpcTimer::new("student_batch_restore");
    let rb = pool::database().await.map_err(|e| ipc_err("student_batch_restore", e))?;
    let assignments = class_assignments
        .unwrap_or_default()
        .into_iter()
        .map(|item| (item.student_id, item.class_id))
        .collect();
    //~ 恢复后不必再次查询，直接修改 is_deleted 为 0、deleted_at 为 None 即可
    student::restore(&rb, ids, assignments)
        .await
        .map_err(|e| ipc_err("student_batch_restore", e))
}

/// 批量修改班级
#[tauri::command]
pub async fn student_batch_set_class(ids: Vec<i64>, class_id: i64) -> Result<Vec<StudentTable>, String> {
    let _timer = IpcTimer::new("student_batch_set_class");
    let rb = pool::database().await.map_err(|e| ipc_err("student_batch_set_class", e))?;
    student::set_class(&rb, ids, class_id)
        .await
        .map_err(|e| ipc_err("student_batch_set_class", e))
}
