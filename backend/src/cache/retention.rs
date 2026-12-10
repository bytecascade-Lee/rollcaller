//! WebView2 缓存回收
//!
//! 必须在任何 webview 创建之前，否则文件被占用、删除必然失败。

use crate::config::app_paths;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tracing::{debug, info, warn};

/// 回收策略
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    /// 两次清理的最小间隔
    pub min_interval: Duration,
    /// 目录占用上限，超过才清理
    pub max_total: u64,
}

/// 默认策略：间隔 7 天、上限 256 MiB
impl Default for Policy {
    fn default() -> Self {
        Policy {
            min_interval: Duration::from_secs(7 * 24 * 60 * 60),
            max_total: 256 * 1024 * 1024,
        }
    }
}

/// 上次清理时间的标记文件名，mtime 即时间
///
/// 位于被回收的目录内部，所以每次整个目录删除后都必须重建。
const PRUNED_MARKER: &str = "pruned";

/// 一次回收的结果
#[derive(Debug, Default)]
pub struct Report {
    /// 清理前目录占用
    pub size: u64,
    /// 成功释放的字节数
    pub freed: u64,
    /// 失败项及原因
    pub failures: Vec<(PathBuf, String)>,
}

/// 按默认策略回收，供启动同步段调用
pub fn prune() -> Report {
    run(
        app_paths::webview2_dir(),
        &marker_path(),
        SystemTime::now(),
        &Policy::default(),
    )
}

/// 标记文件路径：`cache/webview2/pruned`
fn marker_path() -> PathBuf {
    app_paths::webview2_dir().join(PRUNED_MARKER)
}

/// 标记文件的 mtime；缺失或不可读返回 `None`
fn marker_time(marker: &Path) -> Option<SystemTime> {
    fs::metadata(marker).and_then(|meta| meta.modified()).ok()
}

/// 回收一个目录，`marker` 记录上次清理时间
fn run(dir: &Path, marker: &Path, now: SystemTime, policy: &Policy) -> Report {
    let mut report = Report::default();
    let last = marker_time(marker);

    if !interval_elapsed(last, now, policy.min_interval) {
        debug!(
            dir = %dir.display(),
            days = policy.min_interval.as_secs() / 86_400,
            "距上次清理 WebView2 缓存不足最小间隔，跳过"
        );
        return report;
    }

    report.size = crate::util::fs::size_of(dir);
    if !should_prune(report.size, policy) {
        debug!(size = report.size, limit = policy.max_total, "WebView2 缓存未达上限，跳过");
        // 刷新标记
        touch_marker(marker, now, &mut report);
        log_failures(&report);
        return report;
    }

    match fs::remove_dir_all(dir) {
        Ok(()) => {
            report.freed = report.size;
            info!(size = report.size, freed = report.freed, dir = %dir.display(), "已清理 WebView2 缓存");
            // 目录必须重建：WebView2 不保证会自建缺失的用户数据目录
            if let Err(error) = fs::create_dir_all(dir) {
                report.failures.push((dir.to_path_buf(), error.to_string()));
            }
            touch_marker(marker, now, &mut report);
        }
        // 文件被占用，不刷新标记，下次启动再试
        Err(error) => report.failures.push((dir.to_path_buf(), error.to_string())),
    }

    log_failures(&report);
    report
}

/// 距上次清理是否已超过最小间隔；没有标记视为首次启动
fn interval_elapsed(last: Option<SystemTime>, now: SystemTime, min_interval: Duration) -> bool {
    let Some(last) = last else {
        return true;
    };
    match now.duration_since(last) {
        // 时钟回拨（标记落在未来）：按「刚清过」处理，避免反复删
        Err(_) => false,
        Ok(age) => age >= min_interval,
    }
}

/// 占用是否达到清理阈值
fn should_prune(size: u64, policy: &Policy) -> bool {
    size >= policy.max_total
}

/// 刷新标记的 mtime
fn touch_marker(marker: &Path, now: SystemTime, report: &mut Report) {
    if let Err(error) = crate::util::fs::write_atomic(marker, b"") {
        report.failures.push((marker.to_path_buf(), error.to_string()));
        return;
    }
    // 原子写已经把 mtime 落在 now 附近；显式回填一次，便于测试与时钟对齐
    if let Ok(file) = fs::File::options().write(true).open(marker) {
        let _ = file.set_times(fs::FileTimes::new().set_modified(now));
    }
}

fn log_failures(report: &Report) {
    for (path, error) in &report.failures {
        warn!(path = %path.display(), "清理 WebView2 缓存失败：{error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个用例独占的临时目录
    fn scratch(tag: &str) -> PathBuf {
        let dir = app_paths::webview2_dir().join(format!(
            "retention/retention-{tag}-{}",
            &uuid::Uuid::new_v4().to_string()[..8]
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, name: &str, bytes: usize) -> PathBuf {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, vec![b'x'; bytes]).unwrap();
        path
    }

    fn policy(min_interval: Duration, max_total: u64) -> Policy {
        Policy { min_interval, max_total }
    }

    /// 超阈值时整目录清空，目录与标记一起重建
    #[test]
    fn oversized_directory_is_wiped_and_recreated() {
        let root = scratch("wipe");
        let dir = root.join("webview2");
        write(&dir, "EBWebView/Default/Code Cache/js/abc_0", 64);
        write(&dir, "EBWebView/component_crx_cache/xyz.crx", 64);
        write(&dir, "EBWebView/Local State", 8);
        let marker = dir.join(PRUNED_MARKER);

        let report = run(&dir, &marker, SystemTime::now(), &policy(Duration::ZERO, 100));

        assert_eq!(report.freed, 136, "{report:?}");
        assert!(dir.is_dir(), "目录必须重建，否则 WebView2 可能起不来");
        assert!(!dir.join("EBWebView").exists(), "缓存应被清空");
        assert!(marker.is_file(), "标记在被删的目录里，必须重建");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "重建后只剩标记");
        fs::remove_dir_all(&root).ok();
    }

    /// 未达上限时保留，但仍刷新标记
    #[test]
    fn small_directory_is_kept_and_marker_refreshed() {
        let root = scratch("keep");
        let dir = root.join("webview2");
        let cache = write(&dir, "EBWebView/Default/Cache/data_0", 16);
        let marker = dir.join(PRUNED_MARKER);
        let now = SystemTime::now();

        let report = run(&dir, &marker, now, &policy(Duration::ZERO, 1024));

        assert_eq!(report.size, 16, "标记此时还不存在，不该计入");
        assert_eq!(report.freed, 0, "未清理不应有回收量");
        assert!(cache.is_file(), "未超限不得删除");
        assert!(marker.is_file(), "跳过时也要刷新标记");
        assert!(marker_time(&marker).is_some());
        fs::remove_dir_all(&root).ok();
    }

    /// 间隔内直接返回，连大小都不测
    #[test]
    fn fresh_marker_skips_without_measuring() {
        let root = scratch("interval");
        let dir = root.join("webview2");
        write(&dir, "EBWebView/Default/Cache/data_0", 4096);
        let marker = dir.join(PRUNED_MARKER);
        let now = SystemTime::now();
        touch_marker(&marker, now - Duration::from_secs(6 * 24 * 60 * 60), &mut Report::default());

        let report = run(&dir, &marker, now, &Policy::default());

        assert_eq!(report.size, 0, "间隔内不应统计目录大小");
        fs::remove_dir_all(&root).ok();
    }

    /// 间隔已过且超限时清理
    #[test]
    fn expired_marker_triggers_prune() {
        let root = scratch("expired");
        let dir = root.join("webview2");
        write(&dir, "EBWebView/Default/Code Cache/js/abc_0", 512);
        let marker = dir.join(PRUNED_MARKER);
        let now = SystemTime::now();
        touch_marker(&marker, now - Duration::from_secs(8 * 24 * 60 * 60), &mut Report::default());

        let report = run(&dir, &marker, now, &policy(Policy::default().min_interval, 256));

        assert_eq!(report.freed, 512, "{report:?}");
        assert!(marker.is_file(), "标记随目录一起删掉后要重建");
        fs::remove_dir_all(&root).ok();
    }

    /// 时钟回拨导致标记在未来时不删
    #[test]
    fn future_marker_is_treated_as_fresh() {
        let root = scratch("future");
        let dir = root.join("webview2");
        let cache = write(&dir, "EBWebView/Default/Cache/data_0", 4096);
        let marker = dir.join(PRUNED_MARKER);
        let now = SystemTime::now();
        touch_marker(&marker, now + Duration::from_secs(86_400), &mut Report::default());

        let report = run(&dir, &marker, now, &policy(Duration::from_secs(0), 1));

        assert_eq!(report.freed, 0, "{report:?}");
        assert!(cache.is_file());
        fs::remove_dir_all(&root).ok();
    }

    /// 目录不存在时视为 0 字节
    #[test]
    fn missing_directory_is_harmless() {
        let root = scratch("missing");
        let dir = root.join("webview2");
        let marker = dir.join(PRUNED_MARKER);

        let report = run(&dir, &marker, SystemTime::now(), &policy(Duration::ZERO, 1));

        assert_eq!(report.size, 0);
        assert!(report.failures.is_empty(), "{report:?}");
        assert!(marker.is_file(), "目录与标记都应被创建");
        fs::remove_dir_all(&root).ok();
    }

    /// 标记被外部删掉（手动清空缓存）时按首次启动处理：只测量，不误删
    #[test]
    fn lost_marker_falls_back_to_first_run() {
        let root = scratch("lost-marker");
        let dir = root.join("webview2");
        let cache = write(&dir, "EBWebView/Default/Cache/data_0", 16);
        let marker = dir.join(PRUNED_MARKER);

        let report = run(
            &dir,
            &marker,
            SystemTime::now(),
            &policy(Policy::default().min_interval, 1024),
        );

        assert_eq!(report.size, 16);
        assert_eq!(report.freed, 0, "未超限不得删除");
        assert!(cache.is_file());
        assert!(marker.is_file(), "测量后应补写标记");
        fs::remove_dir_all(&root).ok();
    }
}
