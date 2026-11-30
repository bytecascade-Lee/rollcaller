//! 各操作系统的凭据存储初始化。
//!
//! 本模块是唯一允许包含平台相关 `cfg` 属性的模块。
//!
//! 常规构建中 `Store` 为真实的 `KeyringStore`；单元测试构建中为 `MemoryStore`，
//! 因此测试不会触及操作系统的凭据存储。该选择在编译期完成，从而保证所有调用均为
//! 静态分发。
//!
//! 注意：`cfg(test)` 仅在本 crate 被直接测试时生效。下游 crate 的测试看到的是
//! 常规构建，应显式注入 `MemoryStore`。

#[cfg(not(test))]
use crate::credential::models::KeyringStore;
#[cfg(test)]
use crate::credential::models::MemoryStore;
use crate::credential::models::SecretError;

#[cfg(not(test))]
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(test))]
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(test))]
#[cfg(target_os = "windows")]
mod windows;

/// 常规构建所使用的具体存储类型。
#[cfg(not(test))]
pub type Store = KeyringStore;

/// 单元测试构建所使用的具体存储类型。
#[cfg(test)]
pub type Store = MemoryStore;

/// 打开平台存储；在单元测试构建中打开内存存储。
pub(crate) fn open(service: &str) -> Result<Store, SecretError> {
    #[cfg(test)]
    {
        let _ = service;
        Ok(MemoryStore::new())
    }

    #[cfg(not(test))]
    {
        #[cfg(target_os = "windows")]
        {
            windows::open(service)
        }

        #[cfg(target_os = "macos")]
        {
            macos::open(service)
        }

        #[cfg(target_os = "linux")]
        {
            linux::open(service)
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
        {
            let _ = service;
            Err(SecretError::Unsupported("unsupported operating system".into()))
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
compile_error!("credential-keeper supports Windows, macOS, and Linux only");
