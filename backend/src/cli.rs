//! 命令行前端：把解析结果落成输出与退出码

mod args;
mod doctor;

pub use args::{Command, Format, Invocation};

use crate::config::{app_info, app_paths, mode};
use crate::console;
use crate::startup::Launch;
use serde::Serialize;
use serde_json::json;
use std::fmt::Write as _;
use std::process::exit;

/// 用法错误的指路行，只给一行，不重复整份帮助
const USAGE_HINT: &str = "用法：rollcaller <命令> [--json]；全部命令见 rollcaller --help";

/// 帮助左侧列的宽度，命令名与选项共用同一列
const LABEL_WIDTH: usize = 16;

const EXIT_OK: i32 = 0;
const EXIT_FAILURE: i32 = 1;
const EXIT_USAGE: i32 = 2;

/// 解析 argv，命中命令则打印后退出，否则返回图形界面启动参数
///
/// 控制台附着只发生在确认要输出之后；图形界面是否接管终端，由调用方决定。
pub fn parse_or_exit() -> Launch {
    match args::parse(std::env::args_os().skip(1)) {
        Ok(Invocation::Gui(launch)) => launch,
        Ok(Invocation::Command { command, format }) => {
            console::attach(console::Policy::Mandatory);
            exit(print(command, format));
        }
        Err(e) => {
            console::attach(console::Policy::Mandatory);
            eprintln!("rollcaller: {e}");
            eprintln!("{USAGE_HINT}");
            exit(EXIT_USAGE);
        }
    }
}

fn print(command: Command, format: Format) -> i32 {
    match run(command, format) {
        Ok(true) => EXIT_OK,
        Ok(false) => EXIT_FAILURE,
        Err(e) => {
            eprintln!("rollcaller: {e}");
            EXIT_FAILURE
        }
    }
}

/// 返回是否一切正常；当前只有 `--doctor` 可能返回 `false`
fn run(command: Command, format: Format) -> Result<bool, String> {
    match command {
        Command::Help => {
            println!("{}", help_text().trim_end());
            Ok(true)
        }
        Command::Version => print_version(format),
        Command::BuildInfo => print_build_info(format),
        Command::AppPaths => print_app_paths(format),
        Command::Doctor => doctor::run(format),
    }
}

fn print_version(format: Format) -> Result<bool, String> {
    let version = app_info::app_info().version.to_string();
    if format == Format::Json {
        print_json(&json!({ "version": version }))?;
    } else {
        println!("{version}");
    }
    Ok(true)
}

fn print_build_info(format: Format) -> Result<bool, String> {
    if format == Format::Json {
        print_json(app_info::app_info())?;
    } else {
        print_rows(&build_info_rows());
    }
    Ok(true)
}

fn print_app_paths(format: Format) -> Result<bool, String> {
    if format == Format::Json {
        print_json(app_paths::paths())?;
    } else {
        print_rows(&app_paths_rows());
    }
    Ok(true)
}

/// 打印对齐的 `key: value`
fn print_rows(rows: &[(&str, String)]) {
    let width = rows.iter().map(|(key, _)| key.chars().count()).max().unwrap_or(0);
    for (key, value) in rows {
        println!("{key:<width$}: {value}", width = width + 1);
    }
}

/// 打印单个 JSON 对象（`--json` 的唯一输出）
fn print_json<T: Serialize>(value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| format!("序列化失败：{e}"))?;
    println!("{text}");
    Ok(())
}

/// 构建信息可读视图
fn build_info_rows() -> Vec<(&'static str, String)> {
    use crate::util::time::ISO8601;

    let info = app_info::app_info();
    let build = &info.build_info;
    vec![
        ("version", info.version.to_string()),
        (
            "commit",
            format!("{}@{}-{}", build.ref_name, build.abbreviated_hash, build.commit_count),
        ),
        ("commit_time", ISO8601(&build.commit_time).to_string()),
        ("build_time", ISO8601(&build.build_time).to_string()),
        ("target", info.target.clone()),
        ("mode", mode::MODE.to_string()),
    ]
}

/// 应用路径的人类可读视图（键名与 `--json` 的 `AppPaths` 一致）
fn app_paths_rows() -> Vec<(&'static str, String)> {
    vec![
        ("form", app_paths::current_form().to_string()),
        ("root_dir", app_paths::root_dir().display().to_string()),
        ("config_dir", app_paths::config_dir().display().to_string()),
        ("data_dir", app_paths::data_dir().display().to_string()),
        ("cache_dir", app_paths::cache_dir().display().to_string()),
        ("temp_dir", app_paths::temp_dir().display().to_string()),
        ("logs_dir", app_paths::logs_dir().display().to_string()),
        ("webview_dir", app_paths::webview2_dir().display().to_string()),
        ("resources_dir", app_paths::resources_dir().display().to_string()),
    ]
}

/// 帮助文本
///
/// 命令段由 [`args::SPECS`] 生成，环境变量名取自各自的常量。分段顺序即用户的理解顺序：
fn help_text() -> String {
    let mut out = String::new();
    let _ = writeln!(out, "rollcaller — 自动点名");
    let _ = writeln!(out);
    let _ = writeln!(out, "用法：");
    let _ = writeln!(out, "  rollcaller");
    let _ = writeln!(out, "  rollcaller <命令> [--json]");
    let _ = writeln!(out);
    let _ = writeln!(out, "不带命令时启动图形界面；带命令时输出结果，并按退出码表示成败。");
    let _ = writeln!(out);
    let _ = writeln!(out, "命令：");
    for spec in args::SPECS {
        let flags = match spec.short {
            Some(short) => format!("{short}, {}", spec.long),
            None => spec.long.to_string(),
        };
        let _ = writeln!(out, "  {flags:<LABEL_WIDTH$}{}", spec.summary);
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "选项：");
    let _ = writeln!(out, "  {:<LABEL_WIDTH$}输出单个 JSON 对象；对 --help 无效果", "--json");
    let _ = writeln!(out);
    let _ = writeln!(out, "环境变量：");
    let _ = writeln!(out, "  {}", console::ATTACH_ENV);
    let _ = writeln!(out, "    在终端中启动图形界面时，把日志同时写到该终端。默认关闭；");
    let _ = writeln!(out, "    取值为 0、false、off、no、not 或空串时视为关闭。");
    let _ = writeln!(out);
    let _ = writeln!(out, "退出码：");
    let _ = writeln!(out, "  0  命令执行成功");
    let _ = writeln!(out, "  1  运行失败，或自检存在失败项");
    let _ = writeln!(out, "  2  用法错误");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted_keys(value: &serde_json::Value) -> Vec<String> {
        let mut keys: Vec<String> = value.as_object().expect("应为 JSON 对象").keys().cloned().collect();
        keys.sort_unstable();
        keys
    }

    fn sorted_row_keys(rows: &[(&'static str, String)]) -> Vec<String> {
        let mut keys: Vec<String> = rows.iter().map(|(key, _)| key.to_string()).collect();
        keys.sort_unstable();
        keys
    }

    /// 人类视图只能是 JSON 的子集
    #[test]
    fn human_view_is_a_subset_of_json() {
        let info = serde_json::to_value(app_info::app_info()).unwrap();
        let mut allowed = sorted_keys(&info);
        allowed.extend(["commit".to_string(), "mode".to_string()]);
        allowed.sort_unstable();
        let shown = sorted_row_keys(&build_info_rows());
        assert!(
            shown.iter().all(|key| allowed.contains(key)),
            "人类视图出现了 JSON 里没有的键：{shown:?}"
        );

        let paths = serde_json::to_value(app_paths::paths()).unwrap();
        assert_eq!(sorted_row_keys(&app_paths_rows()), sorted_keys(&paths));
    }

    /// 帮助里必须列出每条命令，且用词与解析表一致
    #[test]
    fn help_lists_every_command() {
        let help = help_text();
        for spec in args::SPECS {
            assert!(help.contains(spec.long), "帮助缺少 {}", spec.long);
        }
        assert!(help.contains(console::ATTACH_ENV), "帮助缺少环境变量");
    }
}
