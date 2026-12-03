//! 身份标识命令

use crate::cmd::ipc_err;
use crate::state::identity::{self, Identity};

/// 当前身份
#[tauri::command]
pub fn identity_get() -> Identity {
    identity::get()
}

/// 重置身份
#[tauri::command]
pub fn identity_reset() -> Result<Identity, String> {
    identity::reset().map_err(|error| ipc_err("identity_reset", error))
}
