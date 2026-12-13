use crate::config::app_paths;
use crate::database::pool::{database, db_path};
use crate::database::{migration, pool};
use anyhow::{Context, Result};

pub async fn init() -> Result<()> {
    {
        let rb = database()
            .await
            .with_context(|| format!("初始化数据库连接池失败, 数据目录: {}", app_paths::data_dir().display()))?;
        migration::run(&rb, &db_path()).await.context("数据库迁移失败")?;
    }

    // 迁移会改表结构，而池里的连接可能已经缓存了旧查询结果集（尤其是 `select *`）。
    // 这里把池整个丢弃，后续命令重新建连，避免首次查询按迁移前的列集解码。
    pool::close().await.context("迁移后重置数据库连接池失败")?;
    Ok(())
}
