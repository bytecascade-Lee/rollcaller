//! 进程级凭据存储句柄

use crate::credential::Store;
use anyhow::Context;
use std::sync::LazyLock;

/// 凭据服务名，与打包标识一致
const CREDENTIAL_SERVICE_KEY: &str = "com.serene.client.rollcaller";

/// 首次访问时才打开平台凭据库
///
/// `LazyLock` 保证只尝试一次，失败结果留在 `Err` 里，调用方每次拿到的都是同一份错误，
/// 不会因为反复点击而反复敲系统接口。
static CREDENTIAL_SERVICE: LazyLock<anyhow::Result<Store>> = LazyLock::new(|| {
    crate::credential::open(CREDENTIAL_SERVICE_KEY)
        .with_context(|| format!("打开系统凭据存储失败（服务名 {CREDENTIAL_SERVICE_KEY}）"))
});

/// 取凭据存储句柄
pub fn store() -> anyhow::Result<&'static Store> {
    match &*CREDENTIAL_SERVICE {
        Ok(store) => Ok(store),
        Err(error) => Err(anyhow::anyhow!("{error:#}")),
    }
}
