//! 更新模块的落点布局

use crate::config::app_paths::{AppForm, cache_dir, logs_dir, temp_dir};
use crate::updater::model::{Artifact, UpdateSource};
use anyhow::anyhow;
use semver::Version;
use std::path::PathBuf;

/// 下载工作区 `temp/downloads`
const DOWNLOADS_DIR: &str = "downloads";

/// 正式产物目录 `temp/update/packages`
const PACKAGES_DIR: &str = "update/packages";

/// 解压暂存目录 `temp/update/staging`
const STAGING_DIR: &str = "update/staging";

/// 便携版备份目录 `temp/update/backup`
const BACKUP_DIR: &str = "update/backup";

/// 安装会话配置目录 `temp/update/config`
const CONFIG_DIR: &str = "update/config";

/// 更新器缓存目录 `cache/update/bin`
const UPDATER_BIN_DIR: &str = "update/bin";

/// 更新器日志目录 `logs/u`
const UPDATER_LOG_DIR: &str = "u";

/// 指定更新源的版本清单缓存路径 `cache/update/github/1.2.3.json`
pub fn manifest(source: &UpdateSource, version: &Version) -> PathBuf {
    cache_dir().join(format!("update/{}/{version}.json", source.slug()))
}

/// 下载工作区目录 `temp/downloads`
pub fn downloads_dir() -> PathBuf {
    temp_dir().join(DOWNLOADS_DIR)
}

/// 生成下载中的临时碎片文件路径 `temp/downloads/{随机uuid}.part`
pub fn part() -> PathBuf {
    temp_dir().join(format!(
        "{DOWNLOADS_DIR}/{}.part",
        uuid::Uuid::new_v4().to_string().replace("-", "")
    ))
}

/// 下载完成的安装包 / 压缩包的存放目录 `temp/update/packages`
pub fn packages_dir() -> PathBuf {
    temp_dir().join(PACKAGES_DIR)
}

/// 下载完成的安装包 / 压缩包的存放路径 `temp/update/packages/{file_name}`
pub fn package(file_name: &str) -> PathBuf {
    temp_dir().join(format!("{PACKAGES_DIR}/{file_name}"))
}

/// 凭据对应的正式产物落点（文件名取 url 最后一段）
pub fn package_of(artifact: &Artifact) -> anyhow::Result<PathBuf> {
    let file_name = artifact
        .file_name()
        .ok_or_else(|| anyhow!("下载地址缺少文件名：{}", artifact.url))?;
    Ok(package(&file_name))
}

/// 更新器缓存目录 `cache/update/bin`
pub fn updater_bin_dir() -> PathBuf {
    cache_dir().join(UPDATER_BIN_DIR)
}

/// 更新器可执行文件的存放路径 `cache/update/bin/{file_name}`
pub fn updater_bin_file(file_name: &str) -> PathBuf {
    cache_dir().join(format!("{UPDATER_BIN_DIR}/{file_name}"))
}

/// 解压暂存根目录 `temp/update/staging`
pub fn staging_dir() -> PathBuf {
    temp_dir().join(STAGING_DIR)
}

/// zip 包解压的暂存目录 `temp/update/staging/{portable|develop}-source-{version}/`
pub fn zip_staging(mode: &AppForm, version: &Version) -> PathBuf {
    temp_dir().join(format!("{STAGING_DIR}/{}-source-{version}", mode.slug()))
}

/// 便携版备份根目录 `temp/update/backup`
pub fn backup_dir() -> PathBuf {
    temp_dir().join(BACKUP_DIR)
}

/// 便携版更新时的备份落点 `temp/update/backup/{mode}-backup-{from}-to-{to}-{随机6位uuid}`
pub fn backup(mode: &AppForm, from: &Version, to: &Version) -> PathBuf {
    temp_dir().join(format!(
        "{BACKUP_DIR}/{}-backup-{from}-to-{to}-{}",
        mode.slug(),
        &uuid::Uuid::new_v4().to_string().replace("-", "")[..6]
    ))
}

/// 安装会话配置目录 `temp/update/config`
pub fn update_config_dir() -> PathBuf {
    temp_dir().join(CONFIG_DIR)
}

/// 更新器的安装会话配置文件路径 `temp/update/config/{mode}-config-{from}-to-{to}.json`
pub fn updater_config(mode: &AppForm, from: &Version, to: &Version) -> PathBuf {
    temp_dir().join(format!("{CONFIG_DIR}/{}-config-{from}-to-{to}.json", mode.slug()))
}

/// 更新器日志目录 `logs/u`
pub fn updater_log_dir() -> PathBuf {
    logs_dir().join(UPDATER_LOG_DIR)
}

/// 一次安装会话的更新器日志 `logs/u/{mode}-update-{from}-to-{to}-{微秒}.log`
pub fn updater_log(mode: &AppForm, from: &Version, to: &Version) -> PathBuf {
    logs_dir().join(format!(
        "{UPDATER_LOG_DIR}/{}-update-{from}-to-{to}-{}.log",
        mode.slug(),
        jiff::Timestamp::now().as_microsecond()
    ))
}
