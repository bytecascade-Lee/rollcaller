//! 控制台通道：进程内判定一次，之后只提供只读能力
//!
//! Windows 的 release 以 GUI 子系统构建，系统不会为进程连接控制台——即使从终端启动，
//! `stdout` 也是无效句柄，写入被静默丢弃。所以能不能输出、要不要上色必须在进程最早期判定。
//!
//! 判定顺序是契约：已持有控制台 -> 重定向 -> 开关 -> `AttachConsole`；重定向必须先于附着，
//! 否则 `rollcaller -v > a.txt` 无效。设计取舍见 `docs/architect/终端附着与控制台日志.md`。

use std::sync::OnceLock;
use windows_sys::Win32::Foundation::HANDLE;

/// 判定结果
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    /// 是否存在可用输出通道
    pub output: bool,
    /// 是否启用 ANSI 颜色
    pub ansi: bool,
}

impl Caps {
    /// 没有任何输出通道
    pub const SILENT: Self = Self {
        output: false,
        ansi: false,
    };
}

/// 附着策略
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// 图形界面启动
    ///
    /// 只有 [`ATTACH_ENV`] 为真值才附着，双击 / 自启动保持零控制台
    OptIn,
    /// CLI 命令与用法错误必须写 stdout
    Mandatory,
}

/// 置为真值时，从终端启动的图形界面会附着父进程控制台
pub const ATTACH_ENV: &str = "ROLLCALLER_ATTACH_CONSOLE_ON_WIN32";

static CAPS: OnceLock<Caps> = OnceLock::new();

/// 判定输出通道，必要时附着父进程控制台，必须早于任何输出
pub fn attach(policy: Policy) -> Caps {
    *CAPS.get_or_init(|| detect(policy))
}

/// 已判定的能力；尚未 [`attach`] 时按「无输出通道」处理
pub fn caps() -> Caps {
    CAPS.get().copied().unwrap_or(Caps::SILENT)
}

/// 标准输出的现状
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stdio {
    /// 已持有控制台
    Console,
    /// 指向文件或管道，有输出通道，但没有终端语义
    Redirected,
    /// 无效句柄：双击、自启动、服务
    Absent,
}

/// 已解析过的是否允许附着
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attach {
    Never,
    Always,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    /// 已有控制台
    Keep,
    /// 附着父控制台并重绑标准句柄
    Rebind,
    /// 静默
    Skip,
}

fn detect(policy: Policy) -> Caps {
    let stdio = probe();
    apply(stdio, plan(stdio, policy.attach()))
}

impl Policy {
    fn attach(self) -> Attach {
        match self {
            Self::Mandatory => Attach::Always,
            Self::OptIn if crate::util::env::flag(ATTACH_ENV) => Attach::Always,
            Self::OptIn => Attach::Never,
        }
    }
}

/// 判定顺序：已持有控制台优先，重定向不可被附着覆盖
fn plan(stdio: Stdio, attach: Attach) -> Action {
    match (stdio, attach) {
        (Stdio::Console, _) => Action::Keep,
        (Stdio::Redirected, _) => Action::Skip,
        (Stdio::Absent, Attach::Always) => Action::Rebind,
        (Stdio::Absent, Attach::Never) => Action::Skip,
    }
}

fn apply(stdio: Stdio, action: Action) -> Caps {
    let console = match action {
        Action::Keep => {
            enable_vt_stdout();
            true
        }
        Action::Rebind => rebind_stdout(),
        Action::Skip => false,
    };
    Caps {
        output: console || stdio == Stdio::Redirected,
        ansi: console && color_allowed(),
    }
}

fn probe() -> Stdio {
    use windows_sys::Win32::Storage::FileSystem::{FILE_TYPE_DISK, FILE_TYPE_PIPE, GetFileType};
    use windows_sys::Win32::System::Console::{GetConsoleMode, GetStdHandle, STD_OUTPUT_HANDLE};

    unsafe {
        let stdout = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        if GetConsoleMode(stdout, &mut mode) != 0 {
            return Stdio::Console;
        }
        if matches!(GetFileType(stdout), FILE_TYPE_DISK | FILE_TYPE_PIPE) {
            return Stdio::Redirected;
        }
        Stdio::Absent
    }
}

/// `CONOUT$` 的 `File` 必须活到进程结束，如被 drop，绑上去的句柄立即失效
static CONOUT: OnceLock<Option<std::fs::File>> = OnceLock::new();

fn conout() -> Option<&'static std::fs::File> {
    CONOUT
        .get_or_init(|| std::fs::OpenOptions::new().read(true).write(true).open("CONOUT$").ok())
        .as_ref()
}

/// 把新打开的控制台句柄接到 `stdout` / `stderr` 上
///
/// GUI 子系统进程创建时不会自动挂载父控制台，必须先 `AttachConsole`；未附着时
/// `CONOUT$` 打不开，重绑与随后的所有 `println!` 就一起失效。
///
/// Rust 的 `std::io::stdout()` 每次写入都重新 `GetStdHandle`，所以 `SetStdHandle` 对
/// `println!`、`eprintln!` 与 `tracing` 同时生效，无需重开 CRT 的 `stdout`。
fn rebind_stdout() -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };

    // 只有 `(Stdio::Absent, Attach::Always)` 才走到这里，故不存在重复附着
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return false;
    }
    let Some(file) = conout() else {
        return false;
    };
    let handle = file.as_raw_handle() as HANDLE;
    if unsafe { SetStdHandle(STD_OUTPUT_HANDLE, handle) } == 0 {
        return false;
    }
    unsafe { SetStdHandle(STD_ERROR_HANDLE, handle) };
    enable_vt(handle);
    true
}

fn enable_vt_stdout() {
    use windows_sys::Win32::System::Console::{GetStdHandle, STD_OUTPUT_HANDLE};
    enable_vt(unsafe { GetStdHandle(STD_OUTPUT_HANDLE) });
}

/// 打开虚拟终端序列处理；旧 conhost 不支持时静默降级
fn enable_vt(handle: HANDLE) {
    use windows_sys::Win32::System::Console::{ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleMode};

    let mut mode = 0;
    if unsafe { GetConsoleMode(handle, &mut mode) } != 0 {
        unsafe { SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) };
    }
}

/// 遵循 `NO_COLOR` 与 `TERM=dumb`
fn color_allowed() -> bool {
    crate::util::env::value("NO_COLOR").is_none() && crate::util::env::value("TERM").is_none_or(|term| term != "dumb")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 已持有控制台时永不重新附着，也永远不会因为开关关着就放弃它
    #[test]
    fn existing_console_is_kept() {
        assert_eq!(plan(Stdio::Console, Attach::Never), Action::Keep);
        assert_eq!(plan(Stdio::Console, Attach::Always), Action::Keep);
    }

    /// 重定向优先于附着：否则 `rollcaller -v > a.txt` 会被抢回屏幕
    #[test]
    fn redirect_is_never_overridden() {
        assert_eq!(plan(Stdio::Redirected, Attach::Never), Action::Skip);
        assert_eq!(plan(Stdio::Redirected, Attach::Always), Action::Skip);
    }

    /// 没有控制台时，只有被要求才去附着
    #[test]
    fn attach_happens_only_when_asked() {
        assert_eq!(plan(Stdio::Absent, Attach::Always), Action::Rebind);
        assert_eq!(plan(Stdio::Absent, Attach::Never), Action::Skip);
    }
}
