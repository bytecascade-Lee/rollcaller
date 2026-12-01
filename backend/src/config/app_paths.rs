#[cfg(not(test))]
use directories::ProjectDirs;
use serde::{Serialize, Serializer};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{env, fmt};
use tauri::utils::config::BundleType;
#[cfg(not(debug_assertions))]
use tauri::utils::platform::bundle_type;
use ts_rs::TS;

/// 应用信息常量
const APP_QUALIFIER: &str = "com";
const APP_ORG: &str = "serene";
const APP_NAME: &str = "rollcaller";

const ROOT_MARKER: &str = "pyproject.toml";

/// 安装形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, TS)]
#[ts(export)]
pub enum Installer {
    /// NSIS 安装包
    Nsis,
    /// Windows Installer
    Msi,
    /// macOS 分发形态
    Dmg,
    /// RPM 包
    Rpm,
    /// DEB 包
    Deb,
    /// Pacman 包
    Pacman,
    /// AppImage
    AppImage,
}

impl Installer {
    /// 由 `bundle_type()` 的返回值收敛到分发形态
    #[cfg_attr(debug_assertions, allow(dead_code))]
    fn from_bundle(bundle: BundleType) -> Self {
        match bundle {
            BundleType::Nsis => Self::Nsis,
            BundleType::Msi => Self::Msi,
            BundleType::App | BundleType::Dmg => Self::Dmg,
            BundleType::Rpm => Self::Rpm,
            BundleType::Deb => Self::Deb,
            BundleType::Pacman => Self::Pacman,
            BundleType::AppImage => Self::AppImage,
        }
    }

    /// 文件名安全标识
    const fn slug(self) -> &'static str {
        match self {
            Self::Nsis => "nsis",
            Self::Msi => "msi",
            Self::Dmg => "dmg",
            Self::Rpm => "rpm",
            Self::Deb => "deb",
            Self::Pacman => "pacman",
            Self::AppImage => "appimage",
        }
    }
}

impl fmt::Display for Installer {
    /// 对外展示形态
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Nsis => "NSIS",
            Self::Msi => "MSI",
            Self::Dmg => "DMG",
            Self::Rpm => "RPM",
            Self::Deb => "DEB",
            Self::Pacman => "PACMAN",
            Self::AppImage => "APPIMAGE",
        };
        f.write_str(s)
    }
}

/// 运行形态
#[derive(Debug, Clone, Copy, PartialEq, Eq, TS)]
#[ts(export, type = "`Develop` | `Portable` | `Install(${string})`")]
pub enum AppMode {
    Develop,
    Portable,
    Install(Installer),
}

impl AppMode {
    /// 文件名安全标识：`develop` / `portable` / `nsis` / `msi` / `dmg` / `rpm` / `deb` / `pacman` / `appimage`
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Develop => "develop",
            Self::Portable => "portable",
            Self::Install(installer) => installer.slug(),
        }
    }
}

impl fmt::Display for AppMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Develop => f.write_str("Develop"),
            Self::Portable => f.write_str("Portable"),
            Self::Install(installer) => write!(f, "Install({installer})"),
        }
    }
}

impl Serialize for AppMode {
    /// 对外恒为 `Display`
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// 路径结构体
#[derive(Debug, Serialize)]
pub struct AppPaths {
    mode: AppMode,
    root_dir: PathBuf,
    config_dir: PathBuf,
    data_dir: PathBuf,
    cache_dir: PathBuf,
    temp_dir: PathBuf,
    logs_dir: PathBuf,
    webview_dir: PathBuf,
    resources_dir: PathBuf,
}

/// 懒加载单例
static PATHS: LazyLock<AppPaths> = LazyLock::new(|| {
    let mode = detect_mode();
    let root_dir = detect_root_dir(mode);
    let user_data_dir = detect_user_data_dir(mode, &root_dir);
    AppPaths {
        mode,
        root_dir: root_dir.clone(),
        config_dir: user_data_dir.join("config"),
        data_dir: user_data_dir.join("data"),
        cache_dir: user_data_dir.join("cache"),
        temp_dir: user_data_dir.join("temp"),
        logs_dir: user_data_dir.join("logs"),
        webview_dir: user_data_dir.join("cache/webview2"),
        resources_dir: match mode {
            AppMode::Develop => root_dir.join("resources"),
            AppMode::Portable | AppMode::Install(_) => root_dir,
        },
    }
});

/// 模式检测
fn detect_mode() -> AppMode {
    // 开发模式: debug 构建自动启用
    #[cfg(debug_assertions)]
    return AppMode::Develop;

    #[cfg(not(debug_assertions))]
    match bundle_type() {
        None => AppMode::Portable,
        Some(bundle) => AppMode::Install(Installer::from_bundle(bundle)),
    }
}

fn detect_root_dir(mode: AppMode) -> PathBuf {
    let exe_path = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    match mode {
        AppMode::Develop => {
            exe_path
                .ancestors()
                .filter(|dir| !dir.as_os_str().is_empty()) // 跳过 ancestors 末尾的空路径
                .find(|dir| dir.join(ROOT_MARKER).is_file())
                .map(Path::to_path_buf)
                .expect("无法找到项目根目录")
        }
        AppMode::Portable | AppMode::Install(_) => exe_path,
    }
}

/// 获取用户数据根目录
#[cfg(not(test))]
fn detect_user_data_dir(mode: AppMode, root_dir: &Path) -> PathBuf {
    match mode {
        // 根目录下的 data 文件夹
        AppMode::Develop | AppMode::Portable => root_dir.join("data"),

        // 使用 directories 库获取各平台规范路径
        AppMode::Install(_) => {
            let data_dir = ProjectDirs::from(APP_QUALIFIER, APP_ORG, APP_NAME)
                .map(|proj_dirs| proj_dirs.data_local_dir().to_path_buf())
                .expect("无法确定数据目录");
            #[cfg(target_os = "windows")]
            {
                data_dir
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(|p| p.to_path_buf())
                    .unwrap_or(data_dir) // 如果无法获取 parent，直接返回原 path
            }
            #[cfg(not(target_os = "windows"))]
            {
                data_dir
            }
        }
    }
}

/// 获取用户数据根目录，测试构建：指向 data/test/{uuid}
#[cfg(test)]
fn detect_user_data_dir(_mode: AppMode, root_dir: &Path) -> PathBuf {
    root_dir.join(format!("data/test/{}", &uuid::Uuid::new_v4().to_string()[..6]))
}

/// 获取项目/软件根目录
pub fn root_dir() -> &'static Path {
    &PATHS.root_dir
}

/// 获取配置目录
pub fn config_dir() -> &'static Path {
    &PATHS.config_dir
}

/// 获取数据/数据库目录
pub fn data_dir() -> &'static Path {
    &PATHS.data_dir
}

/// 获取缓存目录
pub fn cache_dir() -> &'static Path {
    &PATHS.cache_dir
}

/// 获取日志目录
pub fn logs_dir() -> &'static Path {
    &PATHS.logs_dir
}

/// 获取临时文件目录
pub fn temp_dir() -> &'static Path {
    &PATHS.temp_dir
}

/// 获取webview目录
pub fn webview2_dir() -> &'static Path {
    &PATHS.webview_dir
}

/// 获取资源文件根目录
pub fn resources_dir() -> &'static Path {
    &PATHS.resources_dir
}

/// 获取当前模式
pub fn current_mode() -> AppMode {
    PATHS.mode
}

/// 获取路径快照（整体序列化用，如 CLI --app-paths）
pub fn paths() -> &'static AppPaths {
    &PATHS
}

/// 判断是否使用自定义目录 (开发模式或便携模式)
///
/// 使用已初始化的 PATHS 而不是重新检测
pub fn is_customized_dir() -> bool {
    matches!(current_mode(), AppMode::Develop | AppMode::Portable)
}

// 单元测试
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paths_initialization() {
        // 确保所有目录路径都能正常获取
        let _config = config_dir();
        let _data = data_dir();
        let _cache = cache_dir();
        let _logs = logs_dir();
        let _temp = temp_dir();

        // 验证路径不为空
        assert!(!config_dir().as_os_str().is_empty());
        assert!(!data_dir().as_os_str().is_empty());
        assert!(!cache_dir().as_os_str().is_empty());
        assert!(!logs_dir().as_os_str().is_empty());
        assert!(!temp_dir().as_os_str().is_empty());
    }

    #[test]
    fn test_mode_detection() {
        let mode = current_mode();
        // 在 debug 模式下应该是 Develop
        #[cfg(debug_assertions)]
        assert_eq!(mode, AppMode::Develop);

        // 在 release 模式下不是 Develop
        if !cfg!(debug_assertions) {
            assert_ne!(mode, AppMode::Develop);
        }
    }

    #[test]
    fn test_uses_custom_dir_consistency() {
        let mode = current_mode();
        let is_customized = is_customized_dir();

        // 验证 is_customized_dir 和 current_mode 的一致性
        match mode {
            AppMode::Develop | AppMode::Portable => assert!(is_customized),
            AppMode::Install(_) => assert!(!is_customized),
        }
    }

    #[test]
    fn test_installer_from_bundle_type() {
        // 全平台总映射
        assert_eq!(Installer::from_bundle(BundleType::Nsis), Installer::Nsis);
        assert_eq!(Installer::from_bundle(BundleType::Msi), Installer::Msi);
        assert_eq!(Installer::from_bundle(BundleType::App), Installer::Dmg);
        assert_eq!(Installer::from_bundle(BundleType::Dmg), Installer::Dmg);
        assert_eq!(Installer::from_bundle(BundleType::Rpm), Installer::Rpm);
        assert_eq!(Installer::from_bundle(BundleType::Deb), Installer::Deb);
        assert_eq!(Installer::from_bundle(BundleType::AppImage), Installer::AppImage);
        assert_eq!(Installer::from_bundle(BundleType::Pacman), Installer::Pacman);
    }

    #[test]
    fn test_slug_and_display() {
        // slug 参与中间产物命名，Display 是对外 wire 形式
        assert_eq!(AppMode::Develop.slug(), "develop");
        assert_eq!(AppMode::Portable.slug(), "portable");
        assert_eq!(AppMode::Develop.to_string(), "Develop");
        assert_eq!(AppMode::Portable.to_string(), "Portable");

        let cases = [
            (Installer::Nsis, "nsis", "NSIS"),
            (Installer::Msi, "msi", "MSI"),
            (Installer::Dmg, "dmg", "DMG"),
            (Installer::Rpm, "rpm", "RPM"),
            (Installer::Deb, "deb", "DEB"),
            (Installer::AppImage, "appimage", "APPIMAGE"),
            (Installer::Pacman, "pacman", "PACMAN"),
        ];
        for (installer, slug, display) in cases {
            assert_eq!(installer.slug(), slug);
            assert_eq!(installer.to_string(), display);
            assert_eq!(AppMode::Install(installer).slug(), slug);
            assert_eq!(AppMode::Install(installer).to_string(), format!("Install({display})"));
        }
    }

    #[test]
    fn test_current_mode_does_not_repeat_detection() {
        // 验证第一次调用后，后续调用不会重复执行检测逻辑
        let mode1 = current_mode();
        let mode2 = current_mode();
        assert_eq!(mode1, mode2);

        // 验证路径一致
        let data1 = data_dir();
        let data2 = data_dir();
        assert_eq!(data1, data2);
    }
}
