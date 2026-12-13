use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::rollcall::{DrawOutcome, DrawRequest, RollcallRoster, RollcallScope};
use crate::database::pool;
use crate::service::rollcall;
use crate::state::rollcall::RollcallState;
use tauri::State;

/// 查询点名范围名册与本次启动的剩余人数
#[tauri::command]
pub async fn rollcall_roster(scope: RollcallScope, state: State<'_, RollcallState>) -> Result<RollcallRoster, String> {
    let _timer = IpcTimer::new("rollcall_roster");
    let rb = pool::database().await.map_err(|e| ipc_err("rollcall_roster", e))?;
    rollcall::roster(&rb, &scope, state.inner())
        .await
        .map_err(|e| ipc_err("rollcall_roster", e))
}

/// 选人并写入点名记录
#[tauri::command]
pub async fn rollcall_draw(req: DrawRequest, state: State<'_, RollcallState>) -> Result<DrawOutcome, String> {
    let _timer = IpcTimer::new("rollcall_draw");
    let rb = pool::database().await.map_err(|e| ipc_err("rollcall_draw", e))?;
    rollcall::draw(&rb, &req, state.inner())
        .await
        .map_err(|e| ipc_err("rollcall_draw", e))
}

/// 重置当前范围的已点名单
#[tauri::command]
pub async fn rollcall_reset_called(scope: RollcallScope, state: State<'_, RollcallState>) -> Result<(), String> {
    let _timer = IpcTimer::new("rollcall_reset_called");
    let rb = pool::database().await.map_err(|e| ipc_err("rollcall_reset_called", e))?;
    rollcall::reset_called(&rb, &scope, state.inner())
        .await
        .map_err(|e| ipc_err("rollcall_reset_called", e))
}
