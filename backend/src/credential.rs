// vendored from bytecascade-Lee/credential-keeper @ v0.1.0

mod models;
mod platform;

pub use models::{MAX_KEY_LEN, MAX_VALUE_LEN, MemoryStore, SecretError, SecretStore};
pub use platform::Store;
pub use secrecy;

/// 打开平台凭据存储。
///
/// 常规构建返回由操作系统支持的真实存储，单元测试构建返回 [`MemoryStore`]。
/// 具体类型在编译期确定。
pub fn open(service: &str) -> Result<Store, SecretError> {
    platform::open(service)
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::ExposeSecret;

    #[test]
    fn unit_tests_use_memory_store() {
        let store = open("com.serene.keyringtest").unwrap();
        store.set("test:key", "value").unwrap();

        assert_eq!(store.get("test:key").unwrap().unwrap().expose_secret(), "value");
        assert_eq!(store.get_required("test:key").unwrap().expose_secret(), "value");
    }
}
