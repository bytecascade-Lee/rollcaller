//! macOS 钥匙串后端。
//!
//! 使用旧版登录钥匙串，对于签名保持一致的应用程序可实现静默访问。若在开发过程中
//! 或签名变更后出现授权提示，请改用数据保护钥匙串。

use crate::credential::models::{KeyringStore, SecretError};

pub(crate) fn open(service: &str) -> Result<KeyringStore, SecretError> {
    let store = apple_native_keyring_store::keychain::Store::new()?;

    KeyringStore::new(store, service)
}
