use crate::common::constant;
#[cfg(test)]
use crate::util::{fs, path, time};
use directories::ProjectDirs;
use serde::{Serialize, Serializer};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::{env, fmt};
use tauri::utils::config::BundleType;
#[cfg(mode = "prod")]
use tauri::utils::platform::bundle_type;

/// 应用信息常量
const APP_QUALIFIER: &str = "com";
const APP_ORG: &str = "serene";
const APP_NAME: &str = "rollcaller";

const ROOT_MARKER: &str = "pyproject.toml";

/// 分发形态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribution {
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
    /// 便携版压缩包
    Portable,
}

impl fmt::Display for Distribution {
    /// 对外展示形态：`NSIS` / `MSI` / `DMG` / `RPM` / `DEB` / `PACMAN` / `APPIMAGE` / `Portable`
    ///
    /// `Portable` 为特殊情况，全大写的 PORTABLE 不符合习惯
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Nsis => "NSIS",
            Self::Msi => "MSI",
            Self::Dmg => "DMG",
            Self::Rpm => "RPM",
            Self::Deb => "DEB",
            Self::Pacman => "PACMAN",
            Self::AppImage => "APPIMAGE",
            Self::Portable => "Portable",
        };
        f.write_str(s)
    }
}

impl From<BundleType> for Distribution {
    fn from(bundle: BundleType) -> Self {
        match bundle {
            BundleType::Nsis => Self::Nsis,
            BundleType::Msi => Self::Msi,
            BundleType::Dmg | BundleType::App => Self::Dmg,
            BundleType::Rpm => Self::Rpm,
            BundleType::Deb => Self::Deb,
            BundleType::Pacman => Self::Pacman,
            BundleType::AppImage => Self::AppImage,
        }
    }
}

impl From<Option<BundleType>> for Distribution {
    fn from(bundle: Option<BundleType>) -> Self {
        bundle.map_or(Self::Portable, Self::from)
    }
}

impl Distribution {
    /// 文件名安全标识：`nsis` / `msi` / `dmg` / `rpm` / `deb` / `pacman` / `appimage` / `portable`
    const fn slug(self) -> &'static str {
        match self {
            Self::Nsis => "nsis",
            Self::Msi => "msi",
            Self::Dmg => "dmg",
            Self::Rpm => "rpm",
            Self::Deb => "deb",
            Self::Pacman => "pacman",
            Self::AppImage => "appimage",
            Self::Portable => "portable",
        }
    }
}

/// 运行形态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppForm {
    Develop,
    Production(Distribution),
}

impl fmt::Display for AppForm {
    /// 对外展示形态：`Develop` / `NSIS` / `MSI` / `DMG` / `RPM` / `DEB` / `PACMAN` / `APPIMAGE` / `Portable`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Develop => f.write_str("Develop"),
            Self::Production(distribution) => write!(f, "{distribution}"),
        }
    }
}

impl Serialize for AppForm {
    /// 对外恒为 `Display`
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl AppForm {
    /// 文件名安全标识：`develop` / `portable` / `nsis` / `msi` / `dmg` / `rpm` / `deb` / `pacman` / `appimage`
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Develop => "develop",
            Self::Production(distribution) => distribution.slug(),
        }
    }
}

/// 路径结构体
#[derive(Debug, Serialize)]
pub struct AppPaths {
    form: AppForm,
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
    let form = detect_form();
    let root_dir = detect_root_dir(form);
    let user_data_dir = detect_user_data_dir(form, &root_dir);

    #[cfg(test)]
    record_test_run(&user_data_dir);

    AppPaths {
        form,
        root_dir: root_dir.clone(),
        config_dir: user_data_dir.join("config"),
        data_dir: user_data_dir.join("data"),
        cache_dir: user_data_dir.join("cache"),
        temp_dir: user_data_dir.join("temp"),
        logs_dir: user_data_dir.join("logs"),
        webview_dir: user_data_dir.join("cache").join("webview2"),
        resources_dir: match form {
            AppForm::Develop => root_dir.join("resources"),
            AppForm::Production(_) => root_dir,
        },
    }
});

/// 运行形态检测
fn detect_form() -> AppForm {
    #[cfg(mode = "dev")]
    return AppForm::Develop;

    // 发布态需要区分 Distribution
    #[cfg(mode = "prod")]
    AppForm::Production(bundle_type().into())
}

fn detect_root_dir(form: AppForm) -> PathBuf {
    let exe_path = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    match form {
        AppForm::Develop => {
            exe_path
                .ancestors()
                .filter(|dir| !dir.as_os_str().is_empty()) // 跳过 ancestors 末尾的空路径
                .find(|dir| dir.join(ROOT_MARKER).is_file())
                .map(Path::to_path_buf)
                .expect("无法找到项目根目录")
        }
        AppForm::Production(_) => exe_path,
    }
}

/// 获取用户数据根目录
fn detect_user_data_dir(form: AppForm, root_dir: &Path) -> PathBuf {
    // 此处使用 #[cfg(test)] 宏会导致下方的 match 被 IDE 提示为 unreachable-code
    if cfg!(test) {
        return root_dir.join(format!("data/tests/test-{}", &TEST_RUN_ID.as_str()[..8]));
    };

    // not test
    match form {
        // 根目录下的 data 文件夹
        AppForm::Develop | AppForm::Production(Distribution::Portable) => root_dir.join("data"),

        // 使用 directories 库获取各平台规范路径
        AppForm::Production(_) => {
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

/// 获取当前运行形态
pub fn current_form() -> AppForm {
    PATHS.form
}

/// 获取路径快照（整体序列化用，如 CLI --app-paths）
pub fn paths() -> &'static AppPaths {
    &PATHS
}

/// 判断是否使用自定义目录（开发形态或便携形态）
///
/// 使用已初始化的 PATHS 而不是重新探测。
pub fn is_customized_dir() -> bool {
    matches!(current_form(), AppForm::Develop | AppForm::Production(Distribution::Portable))
}

/// 测试态的运行标识
#[cfg(test)]
static TEST_RUN_ID: LazyLock<String> = LazyLock::new(|| uuid::Uuid::new_v4().to_string());

/// 测试数据目录的自述文件（`test.json`）
#[cfg(test)]
#[derive(Serialize)]
struct TestRun {
    /// 运行标识，完整 uuid
    run_id: &'static str,
    /// 目录名字，供 `data/tests/tests.jsonl` 关联
    dir_name: String,
    /// 目录的绝对路径
    test_dir: String,
    /// 目录生成的时刻，规范 ISO 8601
    started_at: String,
    /// 编译目标三元组
    target: &'static str,
    pid: u32,
    exe: Option<String>,
    /// 测试进程的 argv
    argv: Vec<String>,
}

/// 向测试数据目录写一次 `test.json`
#[cfg(test)]
fn record_test_run(test_dir: &Path) {
    let record = TestRun {
        run_id: TEST_RUN_ID.as_str(),
        dir_name: test_dir
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        test_dir: path::to_slash(test_dir),
        started_at: time::current_iso_8601(),
        target: constant::sys::TARGET,
        pid: std::process::id(),
        exe: env::current_exe().ok().map(|exe| path::to_slash(&exe)),
        argv: env::args().skip(1).collect(),
    };

    let Ok(bytes) = serde_json::to_string(&record) else {
        return;
    };
    let file = test_dir.join("test.json");
    if let Err(error) = std::fs::create_dir_all(test_dir).and_then(|()| fs::write_atomic(&file, (&bytes).as_ref())) {
        eprintln!("写入测试元数据失败，已忽略: {} ({error})", path::to_slash(&file));
    }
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
    fn test_form_detection() {
        let form = current_form();
        // 开发态从源码树运行，一定是 Develop
        #[cfg(mode = "dev")]
        assert_eq!(form, AppForm::Develop);

        // 发布态走 bundle_type 判定，不会是 Develop
        #[cfg(mode = "prod")]
        assert_ne!(form, AppForm::Develop);
    }

    #[test]
    fn test_uses_custom_dir_consistency() {
        let form = current_form();
        let is_customized = is_customized_dir();

        // 验证 is_customized_dir 和 current_form 的一致性
        match form {
            AppForm::Develop | AppForm::Production(Distribution::Portable) => assert!(is_customized),
            AppForm::Production(_) => assert!(!is_customized),
        }
    }

    #[test]
    fn test_distribution_from_bundle_type() {
        // 全平台总映射
        assert_eq!(Distribution::from(BundleType::Nsis), Distribution::Nsis);
        assert_eq!(Distribution::from(BundleType::Msi), Distribution::Msi);
        assert_eq!(Distribution::from(BundleType::App), Distribution::Dmg);
        assert_eq!(Distribution::from(BundleType::Dmg), Distribution::Dmg);
        assert_eq!(Distribution::from(BundleType::Rpm), Distribution::Rpm);
        assert_eq!(Distribution::from(BundleType::Deb), Distribution::Deb);
        assert_eq!(Distribution::from(BundleType::Pacman), Distribution::Pacman);
        assert_eq!(Distribution::from(BundleType::AppImage), Distribution::AppImage);
        assert_eq!(Distribution::from(None), Distribution::Portable);
    }

    #[test]
    fn test_slug_and_display() {
        // slug 参与中间产物命名；Display 是唯一的对外写法，Serialize 直接沿用它
        assert_eq!(AppForm::Develop.slug(), "develop");
        assert_eq!(AppForm::Develop.to_string(), "Develop");

        let cases = [
            (Distribution::Nsis, "nsis", "NSIS"),
            (Distribution::Msi, "msi", "MSI"),
            (Distribution::Dmg, "dmg", "DMG"),
            (Distribution::Rpm, "rpm", "RPM"),
            (Distribution::Deb, "deb", "DEB"),
            (Distribution::Pacman, "pacman", "PACMAN"),
            (Distribution::AppImage, "appimage", "APPIMAGE"),
            (Distribution::Portable, "portable", "Portable"),
        ];
        for (distribution, slug, display) in cases {
            assert_eq!(distribution.slug(), slug);
            assert_eq!(distribution.to_string(), display);
            assert_eq!(AppForm::Production(distribution).slug(), slug);
            assert_eq!(AppForm::Production(distribution).to_string(), display);
        }
    }

    #[test]
    fn test_current_form_does_not_repeat_detection() {
        // 验证第一次调用后，后续调用不会重复执行检测逻辑
        let form1 = current_form();
        let form2 = current_form();
        assert_eq!(form1, form2);

        // 验证路径一致
        let data1 = data_dir();
        let data2 = data_dir();
        assert_eq!(data1, data2);
    }
}
