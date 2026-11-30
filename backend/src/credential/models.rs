//! 与平台无关的密钥存储接口。
//!
//! 所存储的值是短小的 UTF-8 字符串（API 密钥、标识符、哈希等）。
//! 二进制密钥与大体量载荷不在支持范围内，此类数据应改用保存在此处的密钥加密。

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[cfg(not(test))]
use keyring_core::{CredentialStore, Entry};
use secrecy::{ExposeSecret, SecretString};
use subtle::ConstantTimeEq;
use thiserror::Error;

/// 键的最大允许长度，单位为字节。
pub const MAX_KEY_LEN: usize = 128;

/// 服务名的最大允许长度，单位为字节。
#[cfg(not(test))]
const MAX_SERVICE_LEN: usize = 128;

/// 密钥值的最大允许长度，单位为字节。
///
/// Windows 凭据管理器拒绝超过 2560 字节的数据块，
/// 此处保留少量余量，以便在各平台施加同一上限。
pub const MAX_VALUE_LEN: usize = 2500;

/// 本 crate 所写入凭据的命名空间。
///
/// 键映射或存储格式变更时需提升此版本。
#[cfg(not(test))]
const KEY_NAMESPACE: &str = "v1:";

/// [`SecretStore`] 返回的错误。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SecretError {
    #[error("invalid service name: {0}")]
    InvalidService(String),

    #[error("invalid key: {0}")]
    InvalidKey(String),

    #[error("invalid value: {0}")]
    InvalidValue(String),

    #[error("value is too long: {len} bytes (limit {limit})")]
    ValueTooLong { len: usize, limit: usize },

    #[error("credential not found")]
    NotFound,

    #[error("more than one credential matches the key")]
    Ambiguous,

    #[error("credential store access denied: {0}")]
    AccessDenied(String),

    #[error("credential store failure: {0}")]
    Backend(String),

    #[error("stored value is not valid UTF-8")]
    Encoding,

    #[error("operation not supported: {0}")]
    Unsupported(String),

    #[error("credential store initialization failed: {0}")]
    Init(String),

    #[error("invalid parameter `{param}`: {reason}")]
    InvalidInput { param: String, reason: String },

    #[error("platform attribute `{attribute}` exceeds its limit of {limit}")]
    PlatformLimit { attribute: String, limit: u32 },
}

#[cfg(not(test))]
impl From<keyring_core::Error> for SecretError {
    fn from(error: keyring_core::Error) -> Self {
        use keyring_core::Error as KeyringError;

        match error {
            KeyringError::NoEntry => Self::NotFound,
            KeyringError::Ambiguous(_) => Self::Ambiguous,
            KeyringError::NoStorageAccess(cause) => Self::AccessDenied(cause.to_string()),
            KeyringError::PlatformFailure(cause) => Self::Backend(cause.to_string()),
            KeyringError::BadEncoding(_) => Self::Encoding,
            KeyringError::TooLong(attribute, limit) => Self::PlatformLimit { attribute, limit },
            KeyringError::Invalid(param, reason) => Self::InvalidInput { param, reason },
            KeyringError::NoDefaultStore => Self::Init("no default credential store".into()),
            KeyringError::NotSupportedByStore(reason) => Self::Unsupported(reason),
            other => Self::Backend(other.to_string()),
        }
    }
}

/// 应用其余部分所依赖的最小接口。
///
/// 键应使用小写，Windows 的凭据目标名称不区分大小写，
/// 而 macOS 与 Linux 按大小写敏感方式比较。
pub trait SecretStore: Send + Sync {
    /// 创建或覆盖 `key` 之下的密钥值。
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError>;

    /// 读取 `key` 之下的密钥值。
    ///
    /// 键不存在时返回 `Ok(None)`。
    /// 缺失属于正常状态（首次运行、尚未配置 API 密钥），并非错误；
    /// 若要求条目必须存在，请使用 [`SecretStore::get_required`]。
    ///
    /// 返回值封装于 `SecretString` 中，析构时归零，`Debug` 输出已脱敏；
    /// 读取其内容需使用 `ExposeSecret`。
    fn get(&self, key: &str) -> Result<Option<SecretString>, SecretError>;

    /// 读取必须已存在的密钥值。
    ///
    /// 键缺失时返回 [`SecretError::NotFound`]。
    fn get_required(&self, key: &str) -> Result<SecretString, SecretError> {
        self.get(key)?.ok_or(SecretError::NotFound)
    }

    /// 删除 `key` 之下的密钥值。
    ///
    /// 删除不存在的键视为成功，并不会返回错误。
    fn delete(&self, key: &str) -> Result<(), SecretError>;

    /// 将 `candidate` 与 `key` 之下的值进行比较。
    ///
    /// 这是通用的常量时间相等性检查，所存储的值可以是 API 密钥等其他任意字符串。
    /// 键缺失时返回 `Ok(false)`。长度不一致时立即返回 `false`，因此长度本身未被隐藏。
    fn compare(&self, key: &str, candidate: &str) -> Result<bool, SecretError> {
        match self.get(key)? {
            Some(stored) => Ok(constant_time_eq(stored.expose_secret(), candidate)),
            None => Ok(false),
        }
    }
}

/// 由 keyring-core 凭据存储支撑的 [`SecretStore`] 具体实现。
///
/// 通过 [`crate::credential::open`] 构造；调用方通常使用 [`crate::credential::platform::Store`] 别名，而不直接引用此类型。
#[cfg(not(test))]
#[derive(Clone)]
pub struct KeyringStore {
    store: Arc<CredentialStore>,
    service: String,
}

#[cfg(not(test))]
impl KeyringStore {
    pub(crate) fn new(store: Arc<CredentialStore>, service: &str) -> Result<Self, SecretError> {
        validate_service(service)?;

        Ok(Self {
            store,
            service: service.to_owned(),
        })
    }

    fn entry(&self, key: &str) -> Result<Entry, SecretError> {
        let user = namespaced_key(key);

        Entry::new_in_store(&self.store, &self.service, &user).map_err(SecretError::from)
    }
}

#[cfg(not(test))]
impl SecretStore for KeyringStore {
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
        validate_key(key)?;
        validate_value(value)?;

        self.entry(key)?.set_password(value)?;
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<SecretString>, SecretError> {
        validate_key(key)?;

        match self.entry(key)?.get_password() {
            Ok(value) => Ok(Some(SecretString::from(value))),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn delete(&self, key: &str) -> Result<(), SecretError> {
        validate_key(key)?;

        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

/// 内存版 [`SecretStore`]，用于测试，以及在真实后端可用之前先行接入 UI 代码。
///
/// 不做持久化，也不做加密。
#[derive(Clone, Default)]
pub struct MemoryStore {
    values: Arc<RwLock<HashMap<String, String>>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SecretStore for MemoryStore {
    fn set(&self, key: &str, value: &str) -> Result<(), SecretError> {
        validate_key(key)?;
        validate_value(value)?;

        let mut values = self.values.write().unwrap_or_else(|e| e.into_inner());
        values.insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<SecretString>, SecretError> {
        validate_key(key)?;

        let values = self.values.read().unwrap_or_else(|e| e.into_inner());
        Ok(values.get(key).map(|value| SecretString::from(value.clone())))
    }

    fn delete(&self, key: &str) -> Result<(), SecretError> {
        validate_key(key)?;

        let mut values = self.values.write().unwrap_or_else(|e| e.into_inner());
        values.remove(key);
        Ok(())
    }
}

#[cfg(not(test))]
fn validate_service(service: &str) -> Result<(), SecretError> {
    if service.is_empty() {
        return Err(SecretError::InvalidService("must not be empty".into()));
    }
    if service.len() > MAX_SERVICE_LEN {
        return Err(SecretError::InvalidService(format!("longer than {MAX_SERVICE_LEN} bytes")));
    }
    if !service
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        return Err(SecretError::InvalidService(
            "only ASCII letters, digits, '.', '-' and '_' are allowed".into(),
        ));
    }

    Ok(())
}

fn validate_key(key: &str) -> Result<(), SecretError> {
    if key.is_empty() {
        return Err(SecretError::InvalidKey("must not be empty".into()));
    }
    if key.len() > MAX_KEY_LEN {
        return Err(SecretError::InvalidKey(format!("longer than {MAX_KEY_LEN} bytes")));
    }
    if !key
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b':' | b'/'))
    {
        return Err(SecretError::InvalidKey(
            "only ASCII letters, digits, '.', '-', '_', ':' and '/' are allowed".into(),
        ));
    }

    Ok(())
}

fn validate_value(value: &str) -> Result<(), SecretError> {
    if value.is_empty() {
        return Err(SecretError::InvalidValue("must not be empty".into()));
    }
    if value.len() > MAX_VALUE_LEN {
        return Err(SecretError::ValueTooLong {
            len: value.len(),
            limit: MAX_VALUE_LEN,
        });
    }

    Ok(())
}

#[cfg(not(test))]
fn namespaced_key(key: &str) -> String {
    format!("{KEY_NAMESPACE}{key}")
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();

    if left.len() != right.len() {
        return false;
    }

    left.ct_eq(right).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> MemoryStore {
        MemoryStore::new()
    }

    #[test]
    fn set_and_get_roundtrip() {
        let store = store();
        store.set("api:openai", "sk-test").unwrap();

        assert_eq!(store.get("api:openai").unwrap().unwrap().expose_secret(), "sk-test");
    }

    #[test]
    fn set_overwrites_existing_value() {
        let store = store();
        store.set("api:openai", "old").unwrap();
        store.set("api:openai", "new").unwrap();

        assert_eq!(store.get("api:openai").unwrap().unwrap().expose_secret(), "new");
    }

    #[test]
    fn missing_key_returns_none() {
        let store = store();

        assert!(store.get("missing").unwrap().is_none());
    }

    #[test]
    fn get_required_returns_value() {
        let store = store();
        store.set("api:openai", "sk-test").unwrap();

        assert_eq!(store.get_required("api:openai").unwrap().expose_secret(), "sk-test");
    }

    #[test]
    fn get_required_missing_returns_not_found() {
        let store = store();

        assert!(matches!(store.get_required("missing"), Err(SecretError::NotFound)));
    }

    #[test]
    fn compare_missing_key_returns_false() {
        let store = store();

        assert!(!store.compare("missing", "value").unwrap());
    }

    #[test]
    fn compare_matches_exact_value_only() {
        let store = store();
        let value = "sk-live-abc123";
        store.set("api:openai", value).unwrap();

        assert!(store.compare("api:openai", value).unwrap());
        assert!(!store.compare("api:openai", "sk-live-abc124").unwrap());
        assert!(!store.compare("api:openai", &value.to_uppercase()).unwrap());
    }

    #[test]
    fn delete_removes_value_and_is_idempotent() {
        let store = store();
        store.set("api:openai", "sk-test").unwrap();

        store.delete("api:openai").unwrap();
        assert!(store.get("api:openai").unwrap().is_none());
        store.delete("api:openai").unwrap();
    }

    #[test]
    fn rejects_empty_and_invalid_keys() {
        let store = store();

        assert!(matches!(store.set("", "value"), Err(SecretError::InvalidKey(_))));
        assert!(matches!(
            store.set("contains space", "value"),
            Err(SecretError::InvalidKey(_))
        ));
    }

    #[test]
    fn rejects_empty_and_oversized_values() {
        let store = store();

        assert!(matches!(store.set("key", ""), Err(SecretError::InvalidValue(_))));
        assert!(matches!(
            store.set("key", &"x".repeat(MAX_VALUE_LEN + 1)),
            Err(SecretError::ValueTooLong { .. })
        ));
    }
}
