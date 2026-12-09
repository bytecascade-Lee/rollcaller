//! 进程生命周期命令

use crate::shutdown_hooks;

/// 退出应用
#[tauri::command]
pub fn process_exit() {
    // 钩子要跑异步清理，命令本身立即返回，免得阻塞 IPC
    // 不需要 ipc 计时
    tauri::async_runtime::spawn(async {
        shutdown_hooks::finish_and_exit(0).await;
    });
}
