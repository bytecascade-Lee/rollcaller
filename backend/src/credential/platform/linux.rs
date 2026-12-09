//! Linux Secret Service 后端。
//!
//! 需要 D-Bus 会话总线与已解锁的集合，这在桌面登录会话中属常规情况，但在无头
//! 服务器、容器或 CI 环境中并非如此。

use crate::credential::models::{KeyringStore, SecretError};

pub(crate) fn open(service: &str) -> Result<KeyringStore, SecretError> {
    let store = dbus_secret_service_keyring_store::Store::new()?;

    KeyringStore::new(store, service)
}
