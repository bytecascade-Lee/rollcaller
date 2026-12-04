//! 事务边界，写操作的事务出口
//!
//! 注：`student::create` 一类需要在 `Ok` 分支里主动回滚的决策型流程不适用 [`write`]

use anyhow::Context;
use rbatis::executor::Executor;
use rbatis::{RBatis, RBatisTxExecutor};
use std::future::Future;
use std::pin::Pin;
use tracing::warn;

/// 事务内的工作单元
///
/// 使用显式 `BoxFuture` 而不是 `AsyncFnOnce`：后者在闭包捕获外部引用时无法满足 `for<'a>` 泛化，
/// rustc 抛出 "implementation of `AsyncFnOnce` is not general enough"
pub type TxFuture<'a, T> = Pin<Box<dyn Future<Output = anyhow::Result<T>> + Send + 'a>>;

/// 在一个事务里执行 `f`，返回其返回值
///
/// - `f` 返回 `Ok`：提交事务，提交失败则回滚并返回错误
/// - `f` 返回 `Err`：回滚事务，抛出原错误
pub async fn write<T, F>(rb: &RBatis, f: F) -> anyhow::Result<T>
where
    F: for<'a> FnOnce(&'a RBatisTxExecutor) -> TxFuture<'a, T>,
{
    let tx = rb.acquire_begin().await.context("开启事务失败")?;

    let value = match f(&tx).await {
        Ok(value) => value,
        Err(err) => {
            rollback(&tx).await;
            return Err(err);
        }
    };

    if let Err(err) = tx.commit().await {
        rollback(&tx).await;
        return Err(anyhow::Error::new(err).context("提交事务失败"));
    }
    Ok(value)
}

/// 回滚，失败仅记日志
async fn rollback(tx: &RBatisTxExecutor) {
    if let Err(err) = tx.rollback().await {
        warn!(error = %err, "回滚事务失败");
    }
}
