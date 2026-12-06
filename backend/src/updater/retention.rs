//! 更新残留回收

use crate::updater::constant::UPDATER_VERSION;
use crate::updater::paths;
use semver::Version;
use std::cmp::Reverse;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};
use tracing::{debug, info, warn};

/// 下载碎片的宽限期，启动即开始的下载，其 `.part` 不应被当成残留
const PART_GRACE: Duration = Duration::from_secs(30 * 60);

/// 更新器日志与会话配置的保留期，独立的日志体系，与项目自身日志无关
const RESIDUE_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// 锁定版本的文件名片段 `updater-0.3.0-`
static PINNED_FRAGMENT: LazyLock<String> = LazyLock::new(|| format!("updater-{UPDATER_VERSION}-"));

/// 回收类别
#[derive(Clone, Copy)]
enum Slot {
    Staging,
    Parts,
    Packages,
    Backups,
    Configs,
    Updaters,
    Logs,
}

/// 一次回收的结果
#[derive(Debug, Default)]
pub struct Report {
    /// 删除的解压暂存条目数
    pub staging: usize,
    /// 删除的下载碎片数
    pub parts: usize,
    /// 删除的安装包数
    pub packages: usize,
    /// 删除的备份条目数
    pub backups: usize,
    /// 删除的会话配置数
    pub configs: usize,
    /// 删除的更新器文件数
    pub updaters: usize,
    /// 删除的更新器日志数
    pub logs: usize,
    /// 仍在宽限期内、被跳过的下载碎片
    pub skipped_fresh: usize,
    /// 成功删除的总字节数
    pub freed: u64,
    /// 删除失败的条目及原因
    pub failures: Vec<(PathBuf, String)>,
}

impl Report {
    /// 一共删了几项
    pub fn removed(&self) -> usize {
        self.staging + self.parts + self.packages + self.backups + self.configs + self.updaters + self.logs
    }
}

/// 回收全部更新残留，返回一份可上报的结果
///
/// 开发态同样执行：更新残留是可再生的构建产物，与日志（留作排查现场）不同。
pub fn run(current: &Version) -> Report {
    let mut report = Report::default();
    let now = SystemTime::now();

    prune_staging(&paths::staging_dir(), &mut report);
    prune_parts(&paths::downloads_dir(), now, &mut report);
    prune_packages(&paths::packages_dir(), current, &mut report);
    prune_backups(&paths::backup_dir(), &mut report);
    prune_configs(&paths::update_config_dir(), now, &mut report);
    prune_updater_bin_into(&paths::updater_bin_dir(), None, &mut report);
    prune_logs(&paths::updater_log_dir(), now, &mut report);

    log(&report);
    report
}

/// 文件名是否属于锁定版本的更新器
pub(crate) fn is_pinned_updater(file_name: &str) -> bool {
    file_name.contains(PINNED_FRAGMENT.as_str())
}

/// 只留 `keep` 或最新的锁定版本更新器）
pub(crate) fn prune_updater_bin(dir: &Path, keep: Option<&Path>) {
    let mut report = Report::default();
    prune_updater_bin_into(dir, keep, &mut report);
    log(&report);
}

/// 解压暂存一律清空
fn prune_staging(dir: &Path, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        discard(&entry.path(), Slot::Staging, report);
    }
}

/// 下载碎片宽限期内的保留
fn prune_parts(dir: &Path, now: SystemTime, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("part") {
            continue;
        }
        // 取不到 mtime 或时钟回拨一律按最新处理
        let fresh = entry
            .metadata()
            .ok()
            .and_then(|meta| meta.modified().ok())
            .and_then(|modified| now.duration_since(modified).ok())
            .is_none_or(|age| age < PART_GRACE);
        if fresh {
            report.skipped_fresh += 1;
            continue;
        }
        discard(&path, Slot::Parts, report);
    }
}

/// 安装包留「当前版本」「紧邻其下的最高版本」和「高于当前版本的全部」，供回滚与续装
fn prune_packages(dir: &Path, current: &Version, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut versions: Vec<(Version, PathBuf, SystemTime)> = Vec::new();
    let mut orphans: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        let path = entry.path();
        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        match path.file_name().and_then(|name| name.to_str()).and_then(package_version) {
            Some(version) => versions.push((version, path, modified)),
            None => orphans.push(path),
        }
    }

    let mut keep: Vec<PathBuf> = Vec::new();
    // 当前版本那一份，版本号相同但构建号不同的视为同一版本，比较 precedence
    if let Some(path) = newest_matching(&versions, |version| version.cmp_precedence(current).is_eq()) {
        keep.push(path.to_path_buf());
    }
    // 回滚目标
    if let Some(previous) = highest_where(&versions, |version| version.cmp_precedence(current).is_lt())
        && let Some(path) = newest_matching(&versions, |version| version.cmp_precedence(&previous).is_eq())
    {
        keep.push(path.to_path_buf());
    }
    // 已下载待安装，高于当前版本的全部保留，此处无法得知用户更新策略下的目标版本
    for pending in distinct_higher(&versions, current) {
        if let Some(path) = newest_matching(&versions, |candidate| candidate.cmp_precedence(&pending).is_eq()) {
            keep.push(path.to_path_buf());
        }
    }

    for (_, path, _) in &versions {
        if !keep.contains(path) {
            discard(path, Slot::Packages, report);
        }
    }
    for path in &orphans {
        discard(path, Slot::Packages, report);
    }
}

/// 满足条件里最高的版本，同 precedence 的重复项由调用方再去重
fn highest_where(versions: &[(Version, PathBuf, SystemTime)], predicate: impl Fn(&Version) -> bool) -> Option<Version> {
    versions
        .iter()
        .map(|item| item.0.clone())
        .filter(|version| predicate(version))
        .max_by(|a, b| a.cmp_precedence(b))
}

/// 高于当前版本的各版本,同 precedence 只留一个代表，升序
fn distinct_higher(versions: &[(Version, PathBuf, SystemTime)], current: &Version) -> Vec<Version> {
    let mut pending: Vec<Version> = versions
        .iter()
        .map(|item| item.0.clone())
        .filter(|version| version.cmp_precedence(current).is_gt())
        .collect();
    pending.sort_by(|a, b| a.cmp_precedence(b));
    pending.dedup_by(|a, b| a.cmp_precedence(b).is_eq());
    pending
}

/// 备份只留 mtime 最新的一个目录，平级散文件一并清掉
fn prune_backups(dir: &Path, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut dirs: Vec<(PathBuf, SystemTime)> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let path = entry.path();
        if meta.is_dir() {
            dirs.push((path, meta.modified().unwrap_or(SystemTime::UNIX_EPOCH)));
        } else {
            files.push(path);
        }
    }

    dirs.sort_by_key(|item| Reverse(item.1));
    for (path, _) in dirs.into_iter().skip(1) {
        discard(&path, Slot::Backups, report);
    }
    for path in &files {
        discard(path, Slot::Backups, report);
    }
}

/// 安装会话配置，保留 30 天，供更新失败后对照排查，最新一份永远保留
fn prune_configs(dir: &Path, now: SystemTime, report: &mut Report) {
    prune_by_age(dir, now, Slot::Configs, report);
}

/// 更新器目录保留项之外的任何文件均删除
fn prune_updater_bin_into(dir: &Path, keep: Option<&Path>, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut files: Vec<(PathBuf, SystemTime, u64)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        files.push((entry.path(), meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len()));
    }

    let keep = keep.map(Path::to_path_buf).or_else(|| {
        // 启动期自行挑选：非空的锁定版本里 mtime 最新的那个
        files
            .iter()
            .filter(|item| {
                item.2 > 0
                    && item
                        .0
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(is_pinned_updater)
            })
            .max_by_key(|item| item.1)
            .map(|item| item.0.clone())
    });

    for (path, _, _) in &files {
        if keep.as_deref() == Some(path.as_path()) {
            continue;
        }
        discard(path, Slot::Updaters, report);
    }
}

/// 更新器日志，保留最新一份，其余超龄或空文件删掉
fn prune_logs(dir: &Path, now: SystemTime, report: &mut Report) {
    prune_by_age(dir, now, Slot::Logs, report);
}

/// 按 mtime 回收文件，保留最新一份，空文件与超龄文件删掉
fn prune_by_age(dir: &Path, now: SystemTime, slot: Slot, report: &mut Report) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };

    let mut files: Vec<(PathBuf, SystemTime, u64)> = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() {
            continue;
        }
        files.push((entry.path(), meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len()));
    }
    files.sort_by_key(|item| Reverse(item.1));

    for (index, (path, modified, size)) in files.into_iter().enumerate() {
        if size == 0 {
            discard(&path, slot, report);
            continue;
        }
        if index == 0 {
            continue;
        }
        let expired = now.duration_since(modified).is_ok_and(|age| age > RESIDUE_MAX_AGE);
        if expired {
            discard(&path, slot, report);
        }
    }
}

/// 安装包文件名里的版本：`rollcaller-<version>-<os>-<arch>-<style><ext>`
fn package_version(file_name: &str) -> Option<Version> {
    let rest = file_name.strip_prefix("rollcaller-")?;
    let lowered = rest.to_ascii_lowercase();
    let end = ["-windows-", "-macos-", "-linux-"]
        .iter()
        .filter_map(|marker| lowered.find(marker))
        .min()?;
    Version::parse(&rest[..end]).ok()
}

/// 同一 precedence 档里 mtime 最新的一份
fn newest_matching(versions: &[(Version, PathBuf, SystemTime)], matches: impl Fn(&Version) -> bool) -> Option<&Path> {
    versions
        .iter()
        .filter(|item| matches(&item.0))
        .max_by_key(|item| item.2)
        .map(|item| item.1.as_path())
}

/// 删除一个文件或目录树，返回释放的字节数
fn remove(path: &Path) -> std::io::Result<u64> {
    let freed = size_of(path);
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(freed)
}

/// 条目占用，目录递归求和，取不到的视为 0
fn size_of(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries.flatten().map(|entry| size_of(&entry.path())).sum()
}

/// 删除一项并记录，失败只留痕
fn discard(path: &Path, slot: Slot, report: &mut Report) {
    match remove(path) {
        Ok(freed) => {
            *match slot {
                Slot::Staging => &mut report.staging,
                Slot::Parts => &mut report.parts,
                Slot::Packages => &mut report.packages,
                Slot::Backups => &mut report.backups,
                Slot::Configs => &mut report.configs,
                Slot::Updaters => &mut report.updaters,
                Slot::Logs => &mut report.logs,
            } += 1;
            report.freed += freed;
        }
        Err(error) => report.failures.push((path.to_path_buf(), error.to_string())),
    }
}

fn log(report: &Report) {
    if report.removed() > 0 {
        info!(
            staging = report.staging,
            parts = report.parts,
            packages = report.packages,
            backups = report.backups,
            configs = report.configs,
            updaters = report.updaters,
            logs = report.logs,
            freed = report.freed,
            "已清理更新残留"
        );
    } else {
        debug!(skipped_fresh = report.skipped_fresh, "无更新残留需要清理");
    }
    for (path, error) in &report.failures {
        warn!(path = %path.display(), "清理更新残留失败：{error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个用例独占的临时目录
    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rollcaller-updater-retention-{tag}-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, b"x").expect("写入测试文件");
        path
    }

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    /// 把文件 mtime 推到 `age` 之前
    fn backdate(path: &Path, age: Duration) {
        let when = SystemTime::now().checked_sub(age).unwrap();
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_times(fs::FileTimes::new().set_modified(when)).unwrap();
    }

    #[test]
    fn staging_is_wiped_entirely() {
        let dir = scratch("staging");
        let nested = dir.join("portable-source-0.1.0");
        fs::create_dir_all(&nested).unwrap();
        touch(&nested, "rollcaller.exe");
        touch(&dir, "loose.bin");

        let mut report = Report::default();
        prune_staging(&dir, &mut report);

        assert_eq!(report.staging, 2, "{report:?}");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "暂存目录应被清空");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn parts_respect_grace_and_ignore_foreign_files() {
        let dir = scratch("parts");
        let old = touch(&dir, "old.part");
        backdate(&old, Duration::from_secs(2 * 60 * 60));
        let fresh = touch(&dir, "fresh.part");
        let other = touch(&dir, "notes.txt");

        let mut report = Report::default();
        prune_parts(&dir, SystemTime::now(), &mut report);

        assert!(!old.exists(), "超龄碎片应删除");
        assert!(fresh.exists(), "宽限期内不得删除");
        assert!(other.exists(), "非 .part 不归本函数管");
        assert_eq!(report.parts, 1, "{report:?}");
        assert_eq!(report.skipped_fresh, 1, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn packages_keep_current_previous_and_pending() {
        let dir = scratch("packages-keep");
        let pending_1 = touch(&dir, "rollcaller-0.2.0-windows-x86_64-portable.zip");
        let pending_2 = touch(&dir, "rollcaller-0.1.2-windows-x86_64-portable.zip");
        let current = touch(&dir, "rollcaller-0.1.1-windows-x86_64-setup.exe");
        let previous = touch(&dir, "rollcaller-0.1.0-windows-x86_64-setup.exe");
        let ancient = touch(&dir, "rollcaller-0.0.9-windows-x86_64-setup.exe");

        let mut report = Report::default();
        prune_packages(&dir, &v("0.1.1"), &mut report);

        assert!(pending_1.is_file(), "已下载待安装的必须保留");
        assert!(pending_2.is_file(), "已下载待安装的必须保留");
        assert!(current.is_file(), "当前版本必须保留");
        assert!(previous.is_file(), "上一版必须保留");
        assert!(!ancient.exists(), "隔两代应删除");
        assert_eq!(report.packages, 1, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    /// 当前版本缺席时，高于当前版本的全部保留：本地无从判断哪一版才是 `check` 的目标
    #[test]
    fn packages_keep_all_higher_when_current_missing() {
        let dir = scratch("packages-fallback");
        let near = touch(&dir, "rollcaller-0.1.1-windows-x86_64-setup.exe");
        let far = touch(&dir, "rollcaller-0.1.2-windows-x86_64-setup.exe");

        let mut report = Report::default();
        prune_packages(&dir, &v("0.1.0"), &mut report);

        assert!(near.is_file(), "高版本都要保留");
        assert!(far.is_file(), "高版本都要保留");
        assert_eq!(report.packages, 0, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    /// 同一版本多份（build 元数据不同）只留 mtime 最新的
    #[test]
    fn packages_keep_newest_copy_of_same_version() {
        let dir = scratch("packages-dup");
        let older = touch(&dir, "rollcaller-0.1.1+build.1-windows-x86_64-develop.zip");
        let newer = touch(&dir, "rollcaller-0.1.1+build.2-windows-x86_64-develop.zip");
        backdate(&older, Duration::from_secs(60 * 60));

        let mut report = Report::default();
        prune_packages(&dir, &v("0.1.1"), &mut report);

        assert!(newer.is_file(), "同版本的较新副本应保留");
        assert!(!older.exists(), "同版本的较旧副本应删除");
        assert_eq!(report.packages, 1, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn packages_drop_unparsable_names() {
        let dir = scratch("packages-orphan");
        let junk = touch(&dir, "download.exe");
        let keep = touch(&dir, "rollcaller-0.1.1-windows-x86_64-setup.exe");

        let mut report = Report::default();
        prune_packages(&dir, &v("0.1.1"), &mut report);

        assert!(!junk.exists(), "命名契约外的残留应删除");
        assert!(keep.is_file());
        assert_eq!(report.packages, 1, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn backups_keep_newest_only() {
        let dir = scratch("backups");
        for name in [
            "portable-backup-0.1.0-to-0.1.1-aaaaaa",
            "portable-backup-0.1.1-to-0.1.2-bbbbbb",
        ] {
            let path = dir.join(name);
            fs::create_dir_all(&path).unwrap();
            touch(&path, "rollcaller.exe");
            std::thread::sleep(Duration::from_millis(20));
        }
        let loose = touch(&dir, "stray.txt");

        let mut report = Report::default();
        prune_backups(&dir, &mut report);

        let left: Vec<_> = fs::read_dir(&dir).unwrap().flatten().map(|entry| entry.path()).collect();
        assert_eq!(left.len(), 1, "只留一个备份：{left:?}");
        assert!(left[0].ends_with("portable-backup-0.1.1-to-0.1.2-bbbbbb"), "应留最新的那个");
        assert!(!loose.exists(), "平级散文件应清掉");
        assert_eq!(report.backups, 2, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    /// 会话配置留 30 天：最新一份永远保留，供更新失败后对照排查
    #[test]
    fn configs_keep_recent_and_newest() {
        let dir = scratch("configs");
        let expired = touch(&dir, "portable-config-0.1.0-to-0.1.1.json");
        backdate(&expired, Duration::from_secs(40 * 24 * 60 * 60));
        let recent = touch(&dir, "portable-config-0.1.1-to-0.1.2.json");
        let empty = touch(&dir, "develop-config-0.1.1-to-0.1.2.json");
        fs::write(&empty, b"").unwrap();

        let mut report = Report::default();
        prune_configs(&dir, SystemTime::now(), &mut report);

        assert!(!expired.exists(), "超龄配置应删除");
        assert!(!empty.exists(), "空配置应删除");
        assert!(recent.is_file(), "最新一份永远保留");
        assert_eq!(report.configs, 2, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    /// 唯一一份超龄配置也不删：它就是「更新失败」的现场
    #[test]
    fn configs_keep_the_single_oldest() {
        let dir = scratch("configs-single");
        let only = touch(&dir, "portable-config-0.1.0-to-0.1.1.json");
        backdate(&only, Duration::from_secs(90 * 24 * 60 * 60));

        let mut report = Report::default();
        prune_configs(&dir, SystemTime::now(), &mut report);

        assert_eq!(report.configs, 0, "{report:?}");
        assert!(only.is_file());
        fs::remove_dir_all(&dir).ok();
    }

    /// 只留锁定版本的非空 exe；旧版本、空文件、`.tmp` 全删
    #[test]
    fn updater_bin_keeps_only_pinned_non_empty() {
        let dir = scratch("updater-bin");
        let keep = touch(&dir, &format!("updater-{UPDATER_VERSION}-windows-x86_64.exe"));
        let old = touch(&dir, "updater-0.2.0-windows-x86_64.exe");
        let empty = dir.join(format!("updater-{UPDATER_VERSION}-windows-arm64.exe"));
        fs::write(&empty, b"").unwrap();
        let tmp = touch(&dir, "updater.tmp");

        prune_updater_bin(&dir, None);

        assert!(keep.is_file(), "锁定版本的非空产物必须保留");
        for path in [&old, &empty, &tmp] {
            assert!(!path.exists(), "应删除：{}", path.display());
        }
        fs::remove_dir_all(&dir).ok();
    }

    /// 显式给出 keep 时，连其它锁定产物也一并清掉
    #[test]
    fn updater_bin_keeps_explicit_target_only() {
        let dir = scratch("updater-bin-keep");
        let keep = touch(&dir, &format!("updater-{UPDATER_VERSION}-windows-x86_64.exe"));
        let other = touch(&dir, &format!("updater-{UPDATER_VERSION}-windows-arm64.exe"));

        prune_updater_bin(&dir, Some(&keep));

        assert!(keep.is_file());
        assert!(!other.exists(), "显式 keep 之外的锁定产物也要清掉");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn logs_keep_newest_and_drop_expired() {
        let dir = scratch("logs");
        let offset = Duration::from_secs(40 * 24 * 60 * 60);
        let old = touch(&dir, "portable-update-0.1.0-to-0.1.1-1.log");
        backdate(&old, offset);
        let recent = touch(&dir, "portable-update-0.1.1-to-0.1.2-2.log");
        let empty = touch(&dir, "develop-update-0.1.0-to-0.1.1-3.log");
        fs::write(&empty, b"").unwrap();

        let mut report = Report::default();
        prune_logs(&dir, SystemTime::now(), &mut report);

        assert!(!old.exists(), "超龄日志应删除");
        assert!(!empty.exists(), "空日志应删除");
        assert!(recent.is_file(), "最新一份永远保留");
        assert_eq!(report.logs, 2, "{report:?}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn package_version_follows_asset_naming() {
        assert_eq!(package_version("rollcaller-0.1.2-windows-x86_64-setup.exe"), Some(v("0.1.2")));
        assert_eq!(
            package_version("rollcaller-0.1.0+build.7-windows-x86_64-develop.zip"),
            Some(v("0.1.0+build.7"))
        );
        assert_eq!(
            package_version("rollcaller-1.2.0-rc.1-macos-arm64-portable.zip"),
            Some(v("1.2.0-rc.1"))
        );
        assert_eq!(package_version("win-x86_64-portable.zip"), None, "无版本段的命名不算");
        assert_eq!(package_version("rollcaller-latest-windows-x86_64-setup.exe"), None);
    }
}
