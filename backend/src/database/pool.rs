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

/// 数据库文件路径
pub fn db_path() -> PathBuf {
    if mode::IS_PROD {
        return app_paths::data_dir().join("sqlite.db");
    }

    match env::value(DEVELOP_DATABASE_FILENAME).or_else(|| config_env(DEVELOP_DATABASE_FILENAME)) {
        Some(name) => app_paths::data_dir().join(name),
        None => {
            let path = cargo_config_path();
            error!(
                "开发环境需设置 {DEVELOP_DATABASE_FILENAME}：进程环境变量与 {} 的 [env] 表均未提供",
                path.display()
            );
            process::exit(1)
        }
    }
}

/// `backend/.cargo/config.toml` 的路径
fn cargo_config_path() -> PathBuf {
    app_paths::root_dir().join("backend/.cargo/config.toml")
}

/// 从 cargo 配置的 `[env]` 表取一个键
fn config_env(key: &str) -> Option<String> {
    config_env_at(&cargo_config_path(), key)
}

/// [`config_env`] 的读文件部分，路径外置以便测试指向临时文件
fn config_env_at(path: &Path, key: &str) -> Option<String> {
    // 文件缺失、无权限、非 UTF-8 一律按未设置处理：调用方只关心「能不能拿到名字」
    let text = std::fs::read_to_string(path).ok()?;
    env_table_lookup(&text, key)
}

/// [`config_env`] 的纯文本部分
fn env_table_lookup(text: &str, key: &str) -> Option<String> {
    let mut in_env = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // 任何表头都重新判定归属，`[env]` 之外的键一概不看
        if line.starts_with('[') {
            in_env = line == "[env]";
            continue;
        }
        if !in_env {
            continue;
        }
        if let Some((name, value)) = line.split_once('=')
            && name.trim() == key
        {
            return string_literal(value);
        }
    }
    None
}

/// 取 `= ` 右侧的字符串字面量，尾随注释与空白一并忽略
fn string_literal(value: &str) -> Option<String> {
    let value = value.trim_start();
    let quote = value.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &value[quote.len_utf8()..];
    let literal = &rest[..rest.find(quote)?];
    (!literal.is_empty()).then(|| literal.to_owned())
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
    fn write_config(text: &str) -> PathBuf {
        let dir = app_paths::config_dir();
        std::fs::create_dir_all(dir).expect("创建测试配置目录失败");

        let path = dir.join(format!("database-file-name-{}", &uuid::Uuid::new_v4().to_string()[..8]));
        std::fs::write(&path, text).expect("写入临时配置文件失败");
        path
    }

    /// 双引号、单引号、多余空白与尾随注释都要能剥出裸值
    #[test]
    fn string_literal_reads_quoted_value() {
        assert_eq!(string_literal(" \"a.db\"").as_deref(), Some("a.db"));
        assert_eq!(string_literal(" 'a.db'").as_deref(), Some("a.db"));
        assert_eq!(string_literal(" \"a.db\"  # 说明").as_deref(), Some("a.db"));
        assert_eq!(string_literal(" \"a b.db\" ").as_deref(), Some("a b.db"));
    }

    /// 内联表、裸值、空串、未闭合引号都不能被当成文件名
    #[test]
    fn string_literal_rejects_other_forms() {
        for raw in [
            "",
            " ",
            "abc.db",
            "{ value = \"a.db\", relative = true }",
            "\"\"",
            "'",
            "\"a.db",
        ] {
            assert_eq!(string_literal(raw), None, "{raw:?} 不应被当作文件名");
        }
    }

    /// 只认 `[env]` 段内的键，且遇到别的表头立刻失效
    #[test]
    fn env_table_lookup_only_sees_env_section() {
        let text = "\
[env]
DEVELOP_DATABASE_FILENAME = \"dev.db\"
MIMO_TTS_API_KEY = \"PLACEHOLDER\"

[build]
OTHER = \"1\"
";
        assert_eq!(env_table_lookup(text, KEY).as_deref(), Some("dev.db"));
        assert_eq!(env_table_lookup(text, "MIMO_TTS_API_KEY").as_deref(), Some("PLACEHOLDER"));
        assert_eq!(env_table_lookup(text, "TS_RS_EXPORT_DIR"), None, "内联表应视为未设置");
    }

    /// 同名键出现在别的段里不算；`[env]` 之后的段落同样不算
    #[test]
    fn env_table_lookup_ignores_other_sections() {
        let before = "\
[build]
DEVELOP_DATABASE_FILENAME = \"nope.db\"

[env]
A = \"1\"
";
        assert_eq!(env_table_lookup(before, KEY), None);

        let after = "\
[env]
A = \"1\"

[build]
DEVELOP_DATABASE_FILENAME = \"nope.db\"
";
        assert_eq!(env_table_lookup(after, KEY), None);
    }

    /// 注释行跳过
    #[test]
    fn env_table_lookup_handles_comments_and_crlf() {
        let commented = "\
[env]
# DEVELOP_DATABASE_FILENAME = \"commented.db\"
";
        assert_eq!(env_table_lookup(commented, KEY), None);

        let crlf = "[env]\r\nDEVELOP_DATABASE_FILENAME = \"crlf.db\"\r\n";
        assert_eq!(env_table_lookup(crlf, KEY).as_deref(), Some("crlf.db"));

        let tight = "[env]\nDEVELOP_DATABASE_FILENAME=tight.db\n";
        assert_eq!(env_table_lookup(tight, KEY), None, "裸值不是字符串字面量");
    }

    /// 真实文件
    #[test]
    fn config_env_at_reads_real_file() {
        let path = write_config("[env]\nDEVELOP_DATABASE_FILENAME = \"real.db\"\n");

        assert_eq!(config_env_at(&path, KEY).as_deref(), Some("real.db"));
        assert_eq!(config_env_at(&path, "MISSING_KEY"), None);

        std::fs::remove_file(&path).expect("清理临时配置文件失败");
        assert_eq!(config_env_at(&path, KEY), None, "文件不存在时按未设置处理");
    }
}
