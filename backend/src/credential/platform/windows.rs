//! Windows 凭据管理器后端。

use crate::credential::models::{KeyringStore, SecretError};

pub(crate) fn open(service: &str) -> Result<KeyringStore, SecretError> {
    let store = windows_native_keyring_store::Store::new()?;

    KeyringStore::new(store, service)
}
