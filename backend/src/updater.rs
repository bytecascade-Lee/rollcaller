//! 更新编排：check / download / cancel / install 四个命令的纯 Rust 实现。
//!
//! 不依赖 `AppHandle`，事件靠命令层注入的回调发出；对外只返回裁剪视图 [`UpdateView`]。
//! 迁移表、错误收敛规则见 `docs/architect/自动更新架构-三段式管线与发布链路.md` §3。
//!
//! 三条贯穿全文件的约定：产物路径由凭据现推（磁盘是事实源，路径不入会话）；进度只落
//! 原子槽、不进会话；入口拒绝返回 `Err`，业务失败折叠成 `UpdateView::Error`。

use crate::config::app_paths::{AppForm, current_form};
use crate::state::http_client;
use crate::updater::download::Cancelled;
use model::{Artifact, DownloadProgress, Policy, UpdateError, UpdateSession, UpdateSource, UpdateStatus, UpdateView};
use semver::Version;
use state::{DownloadSlot, UpdaterState};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

pub mod check;
pub mod constant;
pub mod decide;
pub mod download;
pub mod install;
pub mod model;
pub mod paths;
pub mod remote;
pub mod retention;
pub mod state;
pub mod urls;
pub mod verify;

const PROGRESS_BROADCAST_INTERVAL: Duration = Duration::from_millis(100);

/// 当前用户更新策略（TODO(设置存储)：接入用户设置后只需改这一处）
pub fn current_policy() -> Policy {
    Policy::default()
}

/// 生产形态的更新源，`ROLLCALLER_UPDATE_SOURCE` 环境变量优先，缺省回退 CNB
fn resolve_source(form: AppForm) -> UpdateSource {
    if matches!(form, AppForm::Develop) {
        return UpdateSource::Local;
    }
    let raw = crate::util::env::value(constant::ROLLCALLER_UPDATE_SOURCE);
    let source = source_from(raw.as_deref());
    debug!(env = ?raw, source = ?source, "解析更新源");
    source
}

fn source_from(raw: Option<&str>) -> UpdateSource {
    match raw.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("github") => UpdateSource::GitHub,
        _ => UpdateSource::CNB,
    }
}

/// 检查是否有可用更新
///
/// 命中且产物已就绪 → `Downloaded`（恢复现场）；命中未就绪 → `Available`；
/// 无更新 → `UpToDate`；失败 → `Error(Check)`（保留原会话，重试后覆盖）。
pub async fn check(
    state: &UpdaterState,
    current_version: &Version,
    on_view: impl Fn(&UpdateView),
) -> Result<UpdateView, String> {
    let checking = state.mutate(|s| {
        if matches!(s.status, UpdateStatus::Checking | UpdateStatus::Downloading) {
            return Err("更新操作正在进行中，请稍候再试".to_string());
        }
        s.status = UpdateStatus::Checking;
        s.error = None;
        Ok(())
    })?;
    // 迁移帧：前端据此显示"正在检查更新…"，否则界面会从 Idle 直接跳到终态
    on_view(&checking);

    let policy = current_policy();
    let form = current_form();
    let source = resolve_source(form);
    info!(current = %current_version, source = ?source, form = %form.slug(), "检查更新");
    let outcome = check::check(http_client::client(), source, current_version, &policy, form).await;

    // 锁外磁盘探测：命中即恢复为 Downloaded（可跳过下载直接安装），损坏则清除待重下
    let ready = match &outcome {
        Ok(Some(found)) => paths::package_of(&found.artifact)
            .ok()
            .and_then(|path| download::ready(&path, &found.artifact)),
        _ => None,
    };

    let found = match outcome {
        Ok(found) => found,
        Err(e) => {
            // 网络 / 索引 / 清单失败都折叠成 `Error(Check)` 视图、不走 `Err` 出口，
            // 所以必须在这里留痕 —— 否则"为什么没弹出更新"永远查不出原因
            warn!(error = %format!("{e:#}"), "检查更新失败");
            return state.fail(UpdateError::Check(e.to_string()));
        }
    };
    match &found {
        Some(found) => info!(
            version = %found.candidate.info.version,
            severity = ?found.candidate.severity,
            ready = ready.is_some(),
            "发现可用更新"
        ),
        None => info!("已是最新版本"),
    }
    state.mutate(|s| {
        match found {
            Some(found) => {
                s.status = if ready.is_some() {
                    UpdateStatus::Downloaded
                } else {
                    UpdateStatus::Available
                };
                s.candidate = Some(found.candidate);
                s.artifact = Some(found.artifact);
                s.error = None;
            }
            // 无更新：清空会话（作废旧凭据）
            None => {
                s.status = UpdateStatus::UpToDate;
                s.candidate = None;
                s.artifact = None;
                s.error = None;
            }
        }
        Ok(())
    })
}

/// 下载已批准产物
///
/// `Downloaded` 幂等返回；`Checking` / `Downloading` 拒绝；仅 `Available` 或
/// `Error(Download)` 且带凭据时允许进入。产物已就绪则跳过下载（不跳过验签）。
pub async fn download(
    state: &UpdaterState,
    current_version: &Version,
    on_view: impl Fn(&UpdateView),
    on_progress: impl Fn(&DownloadProgress),
) -> Result<UpdateView, String> {
    if state.session().status == UpdateStatus::Downloaded {
        debug!("产物已在本地，跳过下载");
        return Ok(state.view());
    }
    enter_downloading(state)?;

    let plan = match DownloadPlan::new(&state.session(), current_version) {
        Ok(plan) => plan,
        Err(Refusal::SettingsChanged) => {
            return state.fail(UpdateError::Check("更新设置已变更，请重新执行 check".to_string()));
        }
        Err(Refusal::Incomplete) => return Err("更新凭据不完整，请重新执行 check".to_string()),
    };
    let version = plan.version.clone();
    if plan.is_ready() {
        debug!(version = %version, "磁盘上已有校验通过的产物，跳过下载");
        return state.enter(UpdateStatus::Downloaded);
    }

    // 确认真正进入下载：先广播迁移帧，再流式下载
    on_view(&state.view());
    info!(
        version = %version,
        size = plan.artifact.size,
        url = %plan.artifact.url,
        "开始下载更新包"
    );
    let started = Instant::now();
    let result = plan.run(state.slot(), on_progress).await;
    // 进度槽在 `finish()` 里清零，累计字节要先取出来
    let bytes = state.slot().snapshot().downloaded;
    state.slot().finish();

    match result {
        Ok(()) => {
            info!(version = %version, bytes, elapsed_ms = started.elapsed().as_millis(), "下载完成");
            state.enter(UpdateStatus::Downloaded)
        }
        // 用户取消不算错误：回 Available，保留 info 与凭据可重下
        Err(e) if e.downcast_ref::<Cancelled>().is_some() => {
            info!(version = %version, bytes, elapsed_ms = started.elapsed().as_millis(), "下载已取消");
            state.enter(UpdateStatus::Available)
        }
        Err(e) => {
            warn!(version = %version, bytes, error = %format!("{e:#}"), "下载失败");
            state.fail(UpdateError::Download(e.to_string()))
        }
    }
}

/// 下载入口守卫：只允许 `Available` 或"下载失败待重试"进入，进入即置 `Downloading`
fn enter_downloading(state: &UpdaterState) -> Result<UpdateView, String> {
    state.mutate(|s| match s.status {
        UpdateStatus::Checking => Err("检查更新正在进行中，请稍候再试".to_string()),
        UpdateStatus::Downloading => Err("下载已在进行中，请勿重复触发".to_string()),
        UpdateStatus::Available => {
            s.status = UpdateStatus::Downloading;
            Ok(())
        }
        UpdateStatus::Error if matches!(s.error, Some(UpdateError::Download(_))) && s.artifact.is_some() => {
            s.status = UpdateStatus::Downloading;
            s.error = None;
            Ok(())
        }
        _ => Err("尚未检查到可用更新，请先执行 check".to_string()),
    })
}

/// 进入下载前的拒绝原因
enum Refusal {
    /// 用户策略变了（如换成更保守的幅度门槛），旧凭据作废 → 落 `Error(Check)`
    SettingsChanged,
    /// 会话里没有凭据 → 调用顺序错，不改状态
    Incomplete,
}

/// 一次下载的全部输入：复核过的凭据 + 落点
struct DownloadPlan {
    /// 目标版本，只用于日志 —— 产品路径由 `artifact` 现推，版本不参与任何判定
    version: Version,
    artifact: Artifact,
    path: PathBuf,
}

impl DownloadPlan {
    /// 复核会话：策略仍放行、凭据齐全、能推出落点
    fn new(session: &UpdateSession, current: &Version) -> Result<Self, Refusal> {
        let candidate = session.candidate.as_ref().ok_or(Refusal::Incomplete)?;
        if !decide::decide(current, &candidate.info.version, &current_policy(), candidate.severity).is_update() {
            return Err(Refusal::SettingsChanged);
        }
        let artifact = session.artifact.clone().ok_or(Refusal::Incomplete)?;
        let path = paths::package_of(&artifact).map_err(|_| Refusal::Incomplete)?;
        Ok(Self {
            version: candidate.info.version.clone(),
            artifact,
            path,
        })
    }

    /// 磁盘是事实源：产物就绪即跳过下载（不跳过验签）
    fn is_ready(&self) -> bool {
        download::ready(&self.path, &self.artifact).is_some()
    }

    /// 流式下载 + 节流上报（进度只落原子槽，不进会话）
    async fn run(self, slot: &DownloadSlot, mut on_progress: impl FnMut(&DownloadProgress)) -> anyhow::Result<()> {
        let mut last_broadcast = Instant::now();
        download::download(&self.artifact, slot.cancel_flag(), |progress| {
            slot.set_progress(progress);
            if last_broadcast.elapsed() >= PROGRESS_BROADCAST_INTERVAL {
                on_progress(&slot.snapshot());
                last_broadcast = Instant::now();
            }
        })
        .await
        .map(|_| ())
    }
}

/// 取消下载 / 放弃已下载产物
///
/// 下载中仅置取消位（由下载流程收尾回 `Available`）；已下载完成则删产物回 `Available`。
pub fn cancel(state: &UpdaterState) -> Result<UpdateView, String> {
    let session = state.session();

    if session.status == UpdateStatus::Downloaded {
        if let Some(artifact) = session.artifact.as_ref()
            && let Ok(path) = paths::package_of(artifact)
        {
            match std::fs::remove_file(&path) {
                Ok(()) => info!(path = %path.display(), "已放弃下载好的更新包"),
                Err(e) => warn!(path = %path.display(), "删除更新包失败：{e}"),
            }
        }
        return state.enter(UpdateStatus::Available);
    }
    if session.status == UpdateStatus::Downloading {
        info!("已请求取消下载");
        state.slot().request_cancel();
    }
    Ok(state.view())
}

/// 安装已下载产物（成功路径进程退出，安装器接管）
///
/// 仅 `Downloaded` 或 `Error(Install)` 可进入。读盘后**再次**整体验签：`Downloaded` 不代表
/// 产物仍有效，缺盘或损坏一律落 `Error(Download)` 要求重下（否则"重试 install"永远修不好）。
pub async fn install(state: &UpdaterState, current_version: &Version) -> Result<UpdateView, String> {
    let session = state.session();
    ensure_installable(&session)?;

    let artifact = session
        .artifact
        .clone()
        .ok_or_else(|| "更新凭据缺失，请重新 check".to_string())?;
    let path = paths::package_of(&artifact).map_err(|e| format!("{e}，请重新 check"))?;
    let target = session
        .candidate
        .as_ref()
        .map(|c| c.info.version.clone())
        .ok_or_else(|| "目标版本缺失，请重新 check".to_string())?;

    let form = current_form();
    info!(from = %current_version, to = %target, form = %form.slug(), "开始安装更新");

    if let Err(message) = verify_downloaded(&path, &artifact) {
        warn!(path = %path.display(), "安装前验签失败：{message}");
        return state.fail(UpdateError::Download(message));
    }

    // 更新器准备失败属安装阶段问题：重试 install 会重跑 ensure
    if let Err(e) = install::ensure_updater(form).await {
        warn!(error = %format!("{e:#}"), "更新器准备失败");
        return state.fail(UpdateError::Install(format!("更新器准备失败：{e}")));
    }
    if let Err(e) = install::launch(form, &path, current_version, &target) {
        warn!(error = %format!("{e:#}"), "启动安装器失败");
        return state.fail(UpdateError::Install(e.to_string()));
    }

    crate::shutdown_hooks::finish_and_exit(0).await
}

/// 安装入口守卫：只在产物已下载（或安装失败重试）时允许进入
fn ensure_installable(session: &UpdateSession) -> Result<(), String> {
    match session.status {
        UpdateStatus::Checking => Err("检查更新正在进行中，请稍候再试".to_string()),
        UpdateStatus::Downloading => Err("下载进行中，请先完成下载".to_string()),
        UpdateStatus::Downloaded => Ok(()),
        UpdateStatus::Error if matches!(session.error, Some(UpdateError::Install(_))) => Ok(()),
        _ => Err("更新尚未下载完成，请先执行 download".to_string()),
    }
}

/// 读盘 + 整体验签；缺失与损坏都归"重下"
fn verify_downloaded(path: &Path, artifact: &Artifact) -> Result<(), String> {
    if !path.is_file() {
        return Err(format!("下载产物不存在，请重新下载（{}）", path.display()));
    }
    verify::verify_artifact_path(path, artifact).map_err(|e| format!("下载产物校验失败，请重新下载：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_env_selects_github() {
        for raw in ["github", "GitHub", "  GITHUB  ", "\tGitHub\n"] {
            assert_eq!(source_from(Some(raw)), UpdateSource::GitHub, "{raw:?}");
        }
    }

    #[test]
    fn source_env_keeps_cnb() {
        for raw in ["cnb", "CNB", "  CnB  "] {
            assert_eq!(source_from(Some(raw)), UpdateSource::CNB, "{raw:?}");
        }
    }

    #[test]
    fn source_env_falls_back_to_cnb() {
        for raw in [None, Some(""), Some("   "), Some("gitlab"), Some("c nb")] {
            assert_eq!(source_from(raw), UpdateSource::CNB, "{raw:?}");
        }
    }

    #[test]
    fn develop_form_ignores_env() {
        assert_eq!(resolve_source(AppForm::Develop), UpdateSource::Local);
    }
}
