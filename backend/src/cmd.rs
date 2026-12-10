pub mod app_info;
pub mod app_paths;
pub mod attendance_status;
pub mod class;
pub mod export;
pub mod help;
pub mod identity;
pub mod import;
pub mod logger;
pub mod nav;
pub mod process;
pub mod record;
pub mod rollcall;
pub mod student;
pub mod tag;
pub mod tts;
pub mod updater;
pub mod windows;

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

/// IPC 出口错误
///
/// # 为什么在这里
///
/// 命令层是唯一同时知道「哪个操作失败」与「它要显示给用户」的位置。`anyhow` 的
/// `Caused by` 链一旦 `to_string()` 就断开，而前端只保留最外层那一句 —— 完整链必须
/// 趁这一刻落进日志。
///
/// # 只记一次
///
/// `service` 层 `return Err` 时不要记 `error`，一律经由本函数出口，否则一次失败两条
/// 日志。后台路径（更新器 spawn、退出钩子、窗口创建）没有命令出口，只能在原地记。
///
/// # 有意的不对称
///
/// 日志用 `{error:#}` 展开整条链，返回给前端的是 `{error}`，只留最外层，因为弹窗只有一行
pub fn ipc_err(command: &'static str, error: impl Into<anyhow::Error>) -> String {
    let error = error.into();
    tracing::error!(cmd = %command, error = %format!("{error:#}"), "命令执行失败");
    error.to_string()
}

/// IPC 入口拒绝
pub fn ipc_refuse(command: &'static str, message: String) -> String {
    tracing::warn!(cmd = %command, reason = %message, "命令被拒绝");
    message
}

/// 单个命令的累计耗时
#[derive(Debug, Clone, Copy, Default)]
pub struct CommandTiming {
    /// 调用次数
    pub count: u64,
    /// 累计耗时（毫秒）
    pub total_ms: u64,
    /// 单次最长耗时（毫秒）
    pub max_ms: u64,
    /// 最近一次耗时（毫秒）
    pub last_ms: u64,
}

/// 各命令的累计耗时
static TIMINGS: LazyLock<Mutex<HashMap<&'static str, CommandTiming>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// IPC 计时器
///
/// 构造即开始，`Drop` 时记录。必须放在命令体第一行（早于 `database_pool::database()`），
/// 否则建连时间会漏在计时外。
pub struct IpcTimer {
    command: &'static str,
    started: Instant,
}

impl IpcTimer {
    pub fn new(command: &'static str) -> Self {
        Self {
            command,
            started: Instant::now(),
        }
    }
}

impl Drop for IpcTimer {
    fn drop(&mut self) {
        record(self.command, self.started.elapsed());
    }
}

/// 记录一次命令耗时
fn record(command: &'static str, elapsed: Duration) {
    let elapsed_ms = elapsed.as_millis() as u64;
    tracing::debug!(cmd = %command, elapsed_ms = elapsed_ms, "命令耗时");

    let mut timings = TIMINGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let timing = timings.entry(command).or_default();
    timing.count += 1;
    timing.total_ms += elapsed_ms;
    timing.max_ms = timing.max_ms.max(elapsed_ms);
    timing.last_ms = elapsed_ms;
}

/// 各命令的累计耗时快照，按累计耗时降序
#[allow(dead_code)]
pub fn snapshot() -> Vec<(&'static str, CommandTiming)> {
    let timings = TIMINGS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut snapshot: Vec<_> = timings.iter().map(|(&command, &timing)| (command, timing)).collect();
    snapshot.sort_by_key(|(_, timing)| std::cmp::Reverse(timing.total_ms));
    snapshot
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 守卫：每个 async 命令都必须挂 [`IpcTimer`]
    ///
    /// 只认 `#[tauri::command]` 后面那段签名里带 `async` 的函数 —— 同步命令（`app_paths.rs`
    /// 那批纯内存取路径的、`app_info` / `pick` / `logger_set_level`）不计时，测出来恒为 0，
    /// 只是噪音。
    #[test]
    fn every_async_command_is_timed() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/cmd");
        let mut missing = Vec::new();
        let mut total = 0;

        for entry in std::fs::read_dir(&dir).expect("读取 cmd 目录失败") {
            let path = entry.expect("读取目录项失败").path();
            if path.extension() != Some(std::ffi::OsStr::new("rs")) {
                continue;
            }
            let source = std::fs::read_to_string(&path).expect("读取命令文件失败");
            for (name, line) in async_commands(&source) {
                total += 1;
                let needle = format!("IpcTimer::new(\"{name}\")");
                if !source.contains(&needle) {
                    missing.push(format!("{}:{line} {name}", path.display()));
                }
            }
        }

        // 解析器失效时 `missing` 也会是空的，守卫会静默通过，所以先确认确实扫到了命令
        assert!(total > 0, "没有解析到任何 async 命令，扫描逻辑可能已失效");
        assert!(missing.is_empty(), "以下 async 命令缺少 IpcTimer：{missing:#?}");
    }

    /// 找出文件里所有 `#[tauri::command]` + `async` 的函数，返回 (函数名, 签名所在行号)
    fn async_commands(source: &str) -> Vec<(String, usize)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut commands = Vec::new();
        let mut index = 0;

        while index < lines.len() {
            if lines[index].trim() != "#[tauri::command]" {
                index += 1;
                continue;
            }
            // 属性与签名之间可能隔着其它属性或空行
            let mut signature = index + 1;
            while signature < lines.len() && !lines[signature].contains("fn ") {
                signature += 1;
            }
            if signature >= lines.len() {
                break;
            }
            if lines[signature].contains("async ")
                && let Some(name) = command_name(lines[signature])
            {
                commands.push((name, signature + 1));
            }
            index = signature + 1;
        }

        commands
    }

    fn command_name(signature: &str) -> Option<String> {
        let after = signature.split("fn ").nth(1)?;
        Some(after.split('(').next()?.trim().to_string())
    }
}
