use crate::config::{app_paths, mode};
use crate::util::env;
use anyhow::{Context, anyhow};
use parking_lot::RwLock;
use rbatis::RBatis;
use rbdc_sqlite::SqliteDriver;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::{io, process};
use tracing::{error, info};

/// 开发态数据库文件名所对应的环境变量
const DEVELOP_DATABASE_FILENAME: &str = "DEVELOP_DATABASE_FILENAME";

/// cargo 配置里承载环境变量的表名
const ENV_SECTION: &str = "env";

/// 数据库文件路径
pub fn db_path() -> PathBuf {
    if mode::IS_PROD {
        return app_paths::data_dir().join("sqlite.db");
    }

    match env::value(DEVELOP_DATABASE_FILENAME).or_else(|| {
        get_config(
            &app_paths::root_dir().join("backend/.cargo/config.toml"),
            DEVELOP_DATABASE_FILENAME,
        )
    }) {
        Some(name) => app_paths::data_dir().join(name),
        None => {
            error!(
                "开发环境需设置 {DEVELOP_DATABASE_FILENAME}，但进程环境变量与 backend/.cargo/config.toml 的 [env] 表均未提供"
            );
            process::exit(1)
        }
    }
}

fn get_config(path: &Path, key: &str) -> Option<String> {
    let settings = config::Config::builder()
        .add_source(config::File::from(path).format(config::FileFormat::Toml))
        .build()
        .ok()?;

    let env = settings.get_table(ENV_SECTION).ok()?;
    let value = env.get(key)?.clone().into_string().ok()?;
    (!value.is_empty()).then_some(value)
}

/// 用给定路径新建并连接一个 SQLite 连接池
///
/// 生产单例与测试夹具共用同一段 link 逻辑，避免两边的连接参数各写一套后漂移。
async fn link(path: &Path) -> anyhow::Result<RBatis> {
    let rb = RBatis::new();
    let path = path
        .to_str()
        .ok_or_else(|| anyhow!("数据库路径不是合法 UTF-8: {}", path.display()))?;

    rb.link(SqliteDriver {}, &format!("sqlite:{path}"))
        .await
        .with_context(|| format!("连接 SQLite 数据库失败, 数据库文件: {path}"))?;

    Ok(rb)
}

/// 数据库连接池单例
static DATABASE_POOL: LazyLock<DatabasePool> = LazyLock::new(|| DatabasePool { pool: RwLock::new(None) });

/// 数据库连接池管理器
///
/// 管理 SQLite 数据库连接池的生命周期，采用懒加载初始化策略。
/// 内部使用 `Arc` 包装连接池实例，确保克隆时只增加引用计数而不复制数据。
struct DatabasePool {
    pool: RwLock<Option<Arc<RBatis>>>,
}

impl DatabasePool {
    /// 获取单例实例
    fn instance() -> &'static Self {
        &DATABASE_POOL
    }

    /// 初始化数据库连接池
    ///
    /// 如果连接池已存在则直接返回，否则创建新连接池并存储。
    /// 该方法是内部方法，由 `database()` 在需要时自动调用。
    async fn init(&self) -> anyhow::Result<()> {
        // 快速路径：只读检查（不跨 await，安全释放）
        if self.pool.read().is_some() {
            return Ok(());
        }

        let rb = Self::create_pool().await?;

        // 慢路径：加写锁，双重检查
        let mut guard = self.pool.write();
        if guard.is_some() {
            return Ok(());
        }
        *guard = Some(Arc::new(rb));
        Ok(())
    }

    /// 创建连接池
    ///
    /// 使用 [`db_path`] 获取数据库文件路径，连接 SQLite 数据库并返回 `RBatis` 实例。
    async fn create_pool() -> anyhow::Result<RBatis> {
        let db_path = db_path();
        match File::create_new(&db_path) {
            Ok(_) => info!("数据库文件不存在，已创建: {}", db_path.display()),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                info!("数据库文件已存在: {}", db_path.display())
            }
            Err(e) => anyhow::bail!("创建数据库文件失败: {} ({})", db_path.display(), e),
        }
        link(&db_path).await
    }

    /// 获取连接池（内部使用）
    ///
    /// 返回 `Option<Arc<RBatis>>`，如果连接池已初始化则包含 `Arc` 引用。
    /// 克隆 `Arc` 只增加引用计数，不复制底层数据。
    fn get_pool(&self) -> Option<Arc<RBatis>> {
        self.pool.read().clone()
    }
}

/// 获取数据库连接池
///
/// 返回 `Arc<RBatis>` 用于执行数据库操作。
/// 连接池采用懒加载策略，首次调用时自动初始化。
/// 多次调用返回同一个连接池实例（通过 `Arc` 共享）。
///
/// # 返回
/// - `Ok(Arc<RBatis>)`: 成功获取连接池
/// - `Err(std::error::Error)`: 初始化或连接失败
pub async fn database() -> anyhow::Result<Arc<RBatis>> {
    let instance = DatabasePool::instance();

    // 先尝试读锁快速路径
    {
        let guard = instance.pool.read();
        if let Some(ref pool) = *guard {
            return Ok(pool.clone());
        }
    }

    // 未初始化则获取写锁进行初始化
    instance.init().await?;

    // 初始化后再次获取读锁返回
    let guard = instance.pool.read();
    // 这里 unwrap 是安全的，因为刚刚初始化完成
    Ok(guard.as_ref().unwrap().clone())
}

/// 关闭数据库连接池
///
/// 显式关闭连接池，释放所有数据库连接。
/// 通常用于应用优雅退出时清理资源。
/// 关闭后可以再次调用 `database()` 重新初始化。
///
/// # 返回
/// - `Ok(())`: 成功关闭
/// - `Err(std::error::Error)`: 关闭失败
pub async fn close() -> anyhow::Result<()> {
    let instance = DatabasePool::instance();
    let mut guard = instance.pool.write();
    if let Some(pool) = guard.take() {
        // RBatis 没有显式的 close 方法，drop 时会自动清理
        drop(pool);
    }
    Ok(())
}

/// 测试夹具：每个用例一个独立数据库
///
/// 不用 `sqlite::memory:`：连接池按需新建连接，每条内存连接各有一个独立的空库，
/// 迁移建的表只在第一条连接里存在。文件库更接近生产，也天然支持并行测试。
///
/// 库文件在 `data/tests/test-{uuid[..8]}`
#[cfg(test)]
pub mod fixture {
    use super::link;
    use crate::config::app_paths;
    use crate::database::migration;
    use anyhow::Context;
    use rbatis::RBatis;
    use std::path::PathBuf;

    /// 一个跑完全部迁移的空库，`Drop` 时删除库文件
    pub struct Fixture {
        rb: Option<RBatis>,
        path: PathBuf,
    }

    impl std::ops::Deref for Fixture {
        type Target = RBatis;

        fn deref(&self) -> &Self::Target {
            self.rb.as_ref().expect("夹具的连接池已被释放")
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            drop(self.rb.take());
        }
    }

    /// 同步入口：用 tauri 的全局 runtime，避免每个测试各建一个 runtime
    ///
    /// rbatis 的部分 API 会把任务 spawn 到「当前」runtime，`#[tokio::test]` 建出来的
    /// runtime 在测试结束时销毁，悬空任务会丢失提交或回滚。
    pub fn setup() -> Fixture {
        tauri::async_runtime::block_on(create()).expect("创建测试数据库失败")
    }

    async fn create() -> anyhow::Result<Fixture> {
        let dir = app_paths::data_dir();
        std::fs::create_dir_all(dir).with_context(|| format!("创建测试数据目录失败: {}", dir.display()))?;

        let path = dir.join(format!("{}.db", &uuid::Uuid::new_v4().to_string()[..8]));
        let rb = link(&path).await?;
        migration::run(&rb, &path).await?;

        Ok(Fixture { rb: Some(rb), path })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 被测键名取真实用法中的那个
    const KEY: &str = DEVELOP_DATABASE_FILENAME;

    /// 在测试专属的配置目录里放一份临时配置文件
    ///
    /// 扩展名只是让文件看起来像真的，解析格式由 [`get_config`] 显式指定
    fn write_config(text: &str) -> PathBuf {
        let dir = app_paths::config_dir();
        std::fs::create_dir_all(dir).expect("创建测试配置目录失败");

        let path = dir.join(format!("database-file-name-{}.toml", &uuid::Uuid::new_v4().to_string()[..8]));
        std::fs::write(&path, text).expect("写入临时配置文件失败");
        path
    }

    /// 读一次即清理
    fn read(text: &str, key: &str) -> Option<String> {
        let path = write_config(text);
        let value = get_config(&path, key);
        std::fs::remove_file(&path).expect("清理临时配置文件失败");
        value
    }

    /// 双引号、单引号、含空格的值与尾随注释都要能读出裸值
    #[test]
    fn reads_string_values() {
        let text = "\
[env]
DEVELOP_DATABASE_FILENAME = \"a.db\"   # 说明
SINGLE = 'single.db'
SPACED = \"a b.db\"
";
        assert_eq!(read(text, KEY).as_deref(), Some("a.db"));
        assert_eq!(read(text, "SINGLE").as_deref(), Some("single.db"));
        assert_eq!(read(text, "SPACED").as_deref(), Some("a b.db"));
        assert_eq!(read(text, "MISSING_KEY"), None);
    }

    /// CRLF 换行同样能解析
    #[test]
    fn get_config_handles_crlf() {
        assert_eq!(
            read("[env]\r\nDEVELOP_DATABASE_FILENAME = \"crlf.db\"\r\n", KEY).as_deref(),
            Some("crlf.db")
        );
    }

    /// 只认 `[env]` 段内的键：同名键出现在别的段里，或在 `[env]` 之后的段落里，都不算
    #[test]
    fn get_config_only_sees_env_section() {
        let before = "\
[build]
DEVELOP_DATABASE_FILENAME = \"nope.db\"

[env]
MIMO_TTS_API_KEY = \"PLACEHOLDER\"
";
        assert_eq!(read(before, KEY), None);
        assert_eq!(read(before, "MIMO_TTS_API_KEY").as_deref(), Some("PLACEHOLDER"));

        let after = "\
[env]
A = \"1\"

[build]
DEVELOP_DATABASE_FILENAME = \"nope.db\"
";
        assert_eq!(read(after, KEY), None);
    }

    /// 内联表、空串、裸值都不能被当成文件名
    #[test]
    fn get_config_rejects_non_string_values() {
        let text = "\
[env]
DEVELOP_DATABASE_FILENAME = { value = \"a.db\", relative = true }
EMPTY = \"\"
";
        assert_eq!(read(text, KEY), None, "内联表应视为未设置");
        assert_eq!(read(text, "EMPTY"), None, "空串应视为未设置");

        // 裸值不是合法 TOML，整份文件解析失败
        assert_eq!(read("[env]\nDEVELOP_DATABASE_FILENAME=tight.db\n", KEY), None);
    }

    /// 文件不存在时按未设置处理
    #[test]
    fn get_config_tolerates_missing_file() {
        let path = app_paths::config_dir().join("no-such-config.toml");
        assert_eq!(get_config(&path, KEY), None);
    }
}
