//! `--doctor` 一次性给出排障所需的事实与判定

use super::{Format, print_json, print_rows};
use crate::config::{app_info, app_paths};
use crate::database::pool;
use crate::logger;
use crate::util::time::ISO8601;
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// 自检结论
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Ok,
    Warn,
    Fail,
}

impl Level {
    const fn tag(self) -> &'static str {
        match self {
            Self::Ok => "[ OK ]",
            Self::Warn => "[WARN]",
            Self::Fail => "[FAIL]",
        }
    }
}

/// 一条自检结果
#[derive(Serialize)]
struct Check {
    name: &'static str,
    level: Level,
    detail: String,
}

/// `--json` 的完整报告
#[derive(Serialize)]
struct Report<'a> {
    /// 没有任何一项 `Fail`
    ok: bool,
    app: &'a app_info::AppInfo,
    exe: String,
    paths: &'a app_paths::AppPaths,
    checks: Vec<Check>,
}

/// 打印报告；返回是否全部通过，`Warn` 不影响结论
pub(super) fn run(format: Format) -> Result<bool, String> {
    let checks = collect();
    let ok = verdict(&checks);

    if format == Format::Json {
        let report = Report {
            ok,
            app: app_info::app_info(),
            exe: exe_path(),
            paths: app_paths::paths(),
            checks,
        };
        print_json(&report)?;
        return Ok(ok);
    }

    print_report(&checks, ok);
    Ok(ok)
}

fn verdict(checks: &[Check]) -> bool {
    !checks.iter().any(|check| check.level == Level::Fail)
}

fn print_report(checks: &[Check], ok: bool) {
    let info = app_info::app_info();
    let build = &info.build_info;
    println!("{} {}", env!("CARGO_PKG_NAME"), info.version);
    println!();
    // 运行形态已隐含构建态：`Develop` 只出现在 dev 档，`Production(_)` 只出现在 prod 档
    print_rows(&[
        ("form", app_paths::current_form().to_string()),
        ("target", info.target.clone()),
        ("exe", exe_path()),
        (
            "commit",
            format!(
                "{}@{}（{} 次提交）",
                build.ref_name, build.abbreviated_hash, build.commit_count
            ),
        ),
        ("build_time", ISO8601(&build.build_time).to_string()),
        ("root", app_paths::root_dir().display().to_string()),
    ]);

    println!();
    println!("自检：{}", summary(checks));
    let width = checks.iter().map(|check| check.name.chars().count()).max().unwrap_or(0);
    for check in checks {
        println!(
            "  {} {name:<width$}  {detail}",
            check.level.tag(),
            name = check.name,
            detail = check.detail
        );
    }

    println!();
    println!("目录清单见 rollcaller --app-paths，构建细节见 rollcaller --build-info。");
    if !ok {
        println!("结论：存在失败项，请逐条处理后重跑。");
    }
}

fn summary(checks: &[Check]) -> String {
    let count = |level| checks.iter().filter(|check| check.level == level).count();
    format!(
        "通过 {} 项，警告 {} 项，失败 {} 项",
        count(Level::Ok),
        count(Level::Warn),
        count(Level::Fail)
    )
}

fn exe_path() -> String {
    std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|e| format!("<无法获取：{e}>"))
}

fn collect() -> Vec<Check> {
    vec![
        writable_dir("data_dir_writable", app_paths::data_dir(), "首次启动时自动创建"),
        logs_dir(),
        database_file(),
        webview2_cache(),
        webview2_runtime(),
        disk_free(),
    ]
}

/// 目录可写探针
///
/// 目录尚未创建多半是还没首次启动过，记警告而非失败。
fn writable_dir(name: &'static str, dir: &Path, missing: &str) -> Check {
    if !dir.is_dir() {
        return Check {
            name,
            level: Level::Warn,
            detail: format!("{}（尚未创建；{missing}）", dir.display()),
        };
    }
    let probe = dir.join(".doctor-write-probe");
    let result = fs::write(&probe, b"");
    let _ = fs::remove_file(&probe);
    match result {
        Ok(()) => Check {
            name,
            level: Level::Ok,
            detail: format!("{}（可写）", dir.display()),
        },
        Err(e) => Check {
            name,
            level: Level::Fail,
            detail: format!("{}（不可写：{e}）", dir.display()),
        },
    }
}

/// 日志目录：在可写性之外，一并报出文件数、总大小与最新一条的写入时间
fn logs_dir() -> Check {
    let dir = logger::file_dir();
    let base = writable_dir("logs_dir", &dir, "首次启动时自动创建");
    if base.level != Level::Ok {
        return base;
    }
    match scan_logs(&dir) {
        Some(scan) => Check {
            name: "logs_dir",
            level: Level::Ok,
            detail: format!(
                "{}（可写；{} 个文件，共 {}；最新一条 {}）",
                dir.display(),
                scan.files,
                bytes_text(scan.bytes),
                ago_text(scan.newest)
            ),
        },
        None => Check {
            name: "logs_dir",
            level: Level::Ok,
            detail: format!("{}（可写；空目录）", dir.display()),
        },
    }
}

struct LogScan {
    files: usize,
    bytes: u64,
    newest: SystemTime,
}

fn scan_logs(dir: &Path) -> Option<LogScan> {
    let mut scan = LogScan {
        files: 0,
        bytes: 0,
        newest: SystemTime::UNIX_EPOCH,
    };
    for entry in fs::read_dir(dir).ok()?.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        scan.files += 1;
        scan.bytes += meta.len();
        if let Ok(modified) = meta.modified() {
            scan.newest = scan.newest.max(modified);
        }
    }
    (scan.files > 0).then_some(scan)
}

fn ago_text(time: SystemTime) -> String {
    let Ok(age) = SystemTime::now().duration_since(time) else {
        return "时间未知".to_string();
    };
    let seconds = age.as_secs();
    match seconds {
        0..60 => "刚刚".to_string(),
        60..3600 => format!("{} 分钟前", seconds / 60),
        3600..86_400 => format!("{} 小时前", seconds / 3600),
        _ => format!("{} 天前", seconds / 86_400),
    }
}

/// 数据库文件：尚未创建是首次启动前的正常状态
fn database_file() -> Check {
    let path = pool::db_path();
    match fs::metadata(&path) {
        Ok(meta) => Check {
            name: "database_file",
            level: Level::Ok,
            detail: format!("{}（大小 {}）", path.display(), bytes_text(meta.len())),
        },
        Err(_) => Check {
            name: "database_file",
            level: Level::Warn,
            detail: format!("{}（尚未创建；首次启动时自动创建）", path.display()),
        },
    }
}

/// WebView2 缓存占用
fn webview2_cache() -> Check {
    let dir = app_paths::webview2_dir();
    if !dir.is_dir() {
        return Check {
            name: "webview2_cache",
            level: Level::Ok,
            detail: format!("{}（尚未创建）", dir.display()),
        };
    }
    let size = crate::util::fs::size_of(dir);
    let limit = crate::cache::retention::Policy::default().max_total;
    let (level, tail) = if size >= limit {
        (Level::Warn, "已超上限，下次启动时自动清理")
    } else {
        (Level::Ok, "未超上限")
    };
    Check {
        name: "webview2_cache",
        level,
        detail: format!("{} - {}  {tail}）", dir.display(), bytes_text(size)),
    }
}

/// WebView2 运行时：缺失时界面无法渲染，是打包后最常见的启动失败原因
fn webview2_runtime() -> Check {
    let version = registry_string(
        windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
        WEBVIEW2_MACHINE_KEY,
        "pv",
    )
    .or_else(|| {
        registry_string(
            windows_sys::Win32::System::Registry::HKEY_CURRENT_USER,
            WEBVIEW2_USER_KEY,
            "pv",
        )
    });

    match version {
        Some(version) => Check {
            name: "webview2_runtime",
            level: Level::Ok,
            detail: version,
        },
        None => Check {
            name: "webview2_runtime",
            level: Level::Fail,
            detail: "未检测到 WebView2 运行时，界面无法渲染".to_string(),
        },
    }
}

/// 系统级安装落在 `WOW6432Node`，用户级安装落在 HKCU
const WEBVIEW2_MACHINE_KEY: &str =
    r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
const WEBVIEW2_USER_KEY: &str = r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

fn registry_string(root: windows_sys::Win32::System::Registry::HKEY, key: &str, name: &str) -> Option<String> {
    use std::ptr;
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    let key: Vec<u16> = key.encode_utf16().chain([0]).collect();
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();

    // 第一次只问长度，第二次才取内容：注册表值长度不可预知
    let mut bytes = 0u32;
    if unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut bytes,
        )
    } != 0
    {
        return None;
    }

    let mut buffer = vec![0u16; (bytes as usize).div_ceil(2)];
    if unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    } != 0
    {
        return None;
    }

    let len = buffer.iter().position(|&unit| unit == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..len]))
}

/// 数据目录所在卷的剩余空间
fn disk_free() -> Check {
    const FAIL_BELOW: u64 = 128 << 20;
    const WARN_BELOW: u64 = 1 << 30;

    let dir = app_paths::data_dir();
    match free_bytes(dir) {
        Some(free) => Check {
            name: "disk_free",
            level: match free {
                0..FAIL_BELOW => Level::Fail,
                FAIL_BELOW..WARN_BELOW => Level::Warn,
                _ => Level::Ok,
            },
            detail: format!("数据目录所在卷剩余 {}", bytes_text(free)),
        },
        None => Check {
            name: "disk_free",
            level: Level::Warn,
            detail: format!("无法读取 {} 的剩余空间", dir.display()),
        },
    }
}

fn free_bytes(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    // 目录还没建出来时退到最近的已存在祖先，卷是同一个
    let dir = path.ancestors().find(|candidate| candidate.is_dir())?;
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(free)
}

fn bytes_text(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];

    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(level: Level) -> Check {
        Check {
            name: "probe",
            level,
            detail: String::new(),
        }
    }

    #[test]
    fn only_fail_breaks_the_verdict() {
        assert!(verdict(&[check(Level::Ok), check(Level::Warn)]));
        assert!(!verdict(&[check(Level::Ok), check(Level::Fail)]));
    }

    #[test]
    fn bytes_are_scaled_to_the_largest_unit() {
        assert_eq!(bytes_text(0), "0 B");
        assert_eq!(bytes_text(1023), "1023 B");
        assert_eq!(bytes_text(1024), "1.0 KiB");
        assert_eq!(bytes_text(1024 * 1024), "1.0 MiB");
        assert_eq!(bytes_text(3 * 1024 * 1024 * 1024), "3.0 GiB");
    }
}
