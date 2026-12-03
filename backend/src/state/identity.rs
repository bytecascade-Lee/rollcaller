//! 本机身份标识
//!
//! - 首次启动时生成，文件损坏、UUID 非法则重新生成
//! - 写入本地失败时，使用内存中的临时 UUID

use crate::config::app_paths;
use crate::util::fs::write_atomic;
use anyhow::{Context, Result};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock, RwLockReadGuard, RwLockWriteGuard};
use tracing::{debug, info, warn};
use ts_rs::TS;
use uuid::Uuid;

/// 文件名
const FILENAME: &str = "identity.json";

/// 当前文件格式版本
const VERSION: u32 = 1;

/// 身份记录
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Identity {
    /// 文件格式版本
    #[ts(skip)]
    version: u32,

    /// 身份标识
    #[serde(with = "crate::util::serde::uuid_string")]
    #[ts(type = "string")]
    pub id: Uuid,

    /// 生成时间
    #[serde(with = "crate::util::serde::timestamp_iso8601")]
    #[ts(type = "string")]
    pub created_at: Timestamp,
}

impl Identity {
    /// 新生成一份
    fn generate() -> Self {
        Self {
            version: VERSION,
            id: Uuid::new_v4(),
            created_at: Timestamp::from_millisecond(Timestamp::now().as_millisecond()).expect("当前时刻必然可表示为毫秒"),
        }
    }
}

/// 进程内缓存
static IDENTITY: LazyLock<RwLock<Option<Identity>>> = LazyLock::new(|| RwLock::new(None));

/// 当前身份
pub fn get() -> Identity {
    if let Some(identity) = cached() {
        return identity;
    }

    let mut guard = write();
    // 两次取锁之间可能已有别的线程填好了
    if let Some(identity) = *guard {
        return identity;
    }
    let identity = load_or_create(&path());
    *guard = Some(identity);
    identity
}

/// 换一个新 UUID 并立即写入本地
pub fn reset() -> Result<Identity> {
    let mut guard = write();
    let identity = rotate(&path(), guard.as_ref().map(|identity| identity.id))?;
    *guard = Some(identity);
    Ok(identity)
}

/// 读缓存
fn cached() -> Option<Identity> {
    *read()
}

fn read() -> RwLockReadGuard<'static, Option<Identity>> {
    IDENTITY.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn write() -> RwLockWriteGuard<'static, Option<Identity>> {
    IDENTITY.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn path() -> PathBuf {
    app_paths::config_dir().join(FILENAME)
}

/// 加载
fn load_or_create(path: &Path) -> Identity {
    if path.is_file() {
        match load(path) {
            Ok(identity) => return identity,
            Err(error) => warn!("身份文件不可用，重新生成：{error:#}"),
        }
    } else {
        debug!("身份文件缺失，生成新的：{}", path.display());
    }

    let identity = Identity::generate();
    if let Err(error) = save(path, &identity) {
        // 一次运行只记一次：结果已进缓存，后续调用不再重试写盘
        tracing::error!("身份标识无法落盘，本次运行使用临时标识：{error:#}");
    }
    identity
}

/// 读取并校验
fn load(path: &Path) -> Result<Identity> {
    let text = fs::read_to_string(path).with_context(|| format!("读取 {} 失败", path.display()))?;
    let identity: Identity = serde_json::from_str(&text).with_context(|| format!("解析 {} 失败", path.display()))?;
    if identity.version != VERSION {
        // 版本比本程序新也照用：宁可留着一个能用的 id，也好过把它删掉重发一个
        warn!(
            version = identity.version,
            expected = VERSION,
            "身份文件版本与预期不符，按当前格式使用"
        );
    }
    Ok(identity)
}

/// 写盘
fn save(path: &Path, identity: &Identity) -> Result<()> {
    let mut text = serde_json::to_string_pretty(identity).context("序列化身份记录失败")?;
    text.push('\n');
    write_atomic(path, text.as_bytes()).with_context(|| format!("写入 {} 失败", path.display()))
}

/// 生成新身份、写盘、回报旧值
fn rotate(path: &Path, previous: Option<Uuid>) -> Result<Identity> {
    let identity = Identity::generate();
    save(path, &identity)?;
    match previous {
        Some(old) => info!(old = %old, new = %identity.id, "身份标识已重置"),
        None => info!(id = %identity.id, "身份标识已生成"),
    }
    Ok(identity)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个测试一个独立目录：互不干扰，也不碰 `app_paths` 的测试分支
    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("rollcaller-identity-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).expect("创建临时目录失败");
        dir
    }

    #[test]
    fn creates_then_reuses() {
        let path = temp_dir().join(FILENAME);

        let first = load_or_create(&path);
        assert!(path.is_file(), "首次加载应写盘");

        let second = load_or_create(&path);
        assert_eq!(first.id, second.id, "再次加载必须拿到同一个 id");
        // 时间也必须相等
        assert_eq!(first.created_at, second.created_at);
    }

    #[test]
    fn corrupt_file_is_replaced() {
        let path = temp_dir().join(FILENAME);
        fs::write(&path, "{ 这不是 JSON").unwrap();

        let identity = load_or_create(&path);
        assert_eq!(identity.id, load(&path).expect("损坏文件应被重写成合法内容").id);
    }

    #[test]
    fn empty_file_is_replaced() {
        let path = temp_dir().join(FILENAME);
        fs::write(&path, "").unwrap();

        let identity = load_or_create(&path);
        assert!(identity.id != Uuid::nil());
        assert!(path.is_file());
    }

    #[test]
    fn invalid_uuid_is_replaced() {
        let path = temp_dir().join(FILENAME);
        fs::write(
            &path,
            r#"{"version":1,"id":"not-a-uuid","created_at":"2026-12-03T13:00:00.000Z"}"#,
        )
        .unwrap();

        let identity = load_or_create(&path);
        assert!(!identity.id.is_nil());
        assert_ne!(identity.id.to_string(), "not-a-uuid");
        // 重写后必须能被正常读回
        assert_eq!(load(&path).unwrap().id, identity.id);
    }

    #[test]
    fn newer_version_is_still_used() {
        let path = temp_dir().join(FILENAME);
        let id = Uuid::new_v4();
        fs::write(
            &path,
            format!(r#"{{"version":99,"id":"{id}","created_at":"2026-12-03T13:00:00.000Z"}}"#),
        )
        .unwrap();

        let identity = load_or_create(&path);
        assert_eq!(identity.id, id, "版本不认识也应沿用，不该把它删掉");
    }

    #[test]
    fn rotate_replaces_id_on_disk() {
        let path = temp_dir().join(FILENAME);
        let first = load_or_create(&path);

        let second = rotate(&path, Some(first.id)).unwrap();
        assert_ne!(second.id, first.id);
        assert_eq!(load(&path).unwrap().id, second.id);
    }

    #[test]
    fn json_shape() {
        let path = temp_dir().join(FILENAME);
        let identity = load_or_create(&path);

        let text = fs::read_to_string(&path).unwrap();
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["version"], serde_json::json!(VERSION));
        assert_eq!(value["id"], serde_json::json!(identity.id.to_string()));
        // 规范 ISO 8601：UTC + 三位小数
        let created_at = value["created_at"].as_str().unwrap();
        assert!(created_at.ends_with('Z'), "created_at 应为 UTC：{created_at}");
        assert_eq!(created_at.len(), "2026-12-03T13:00:00.000Z".len());
        assert!(text.ends_with('\n'), "文件应以换行结尾");
    }
}
