use crate::startup::Launch;
use crate::state::nav::NavState;
use crate::state::rollcall::RollcallState;
use crate::windows::app_window;
use crate::windows::common::WindowKind;
use tauri::Manager;
use updater::state::UpdaterState;

mod bootstrap;
mod cache;
mod cli;
mod cmd;
mod common;
mod config;
mod console;
mod credential;
mod database;
mod logger;
mod repo;
mod service;
mod shutdown_hooks;
mod startup;
mod state;
mod updater;
mod util;
mod windows;

/// 进程入口
///
/// 首先解释命令行参数，未命中时进入图形界面
pub fn start() -> ! {
    let launch = cli::parse_or_exit();
    console::attach(console::Policy::OptIn);
    tauri::async_runtime::block_on(run(launch));
    std::process::exit(0)
}

async fn run(launch: Launch) {
    tauri::Builder::default()
        // 更新管线共享状态
        .manage(UpdaterState::default())
        // 跨窗口导航的待取载荷
        .manage(NavState::default())
        // 点名已点名单：只活在本次进程内
        .manage(RollcallState::default())
        .setup(move |app| init(app, launch))
        .on_window_event(|window, event| match event {
            // 主窗口关闭 = 应用退出：帮助窗口是独立顶层窗口，不能让它把进程留住
            tauri::WindowEvent::CloseRequested { api, .. } => {
                if WindowKind::from_host(window.label()) == Some(WindowKind::App) {
                    api.prevent_close();
                    // 清理钩子必须跑完，所以不走 Tauri 的默认退出路径
                    tauri::async_runtime::spawn(async {
                        shutdown_hooks::finish_and_exit(0).await;
                    });
                }
            }
            // 窗口销毁时清掉待取载荷
            tauri::WindowEvent::Destroyed => {
                if let Some(kind) = WindowKind::from_host(window.label()) {
                    window.app_handle().state::<NavState>().clear(kind);
                }
            }
            _ => {}
        })
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_decorum::init())
        .plugin(tauri_plugin_prevent_default::init_with_manual_injection())
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cmd| {}))
        .invoke_handler(tauri::generate_handler![
            crate::cmd::attendance_status::attendance_status_list,
            crate::cmd::attendance_status::attendance_status_create,
            crate::cmd::attendance_status::attendance_status_update,
            crate::cmd::attendance_status::attendance_status_delete,
            crate::cmd::attendance_status::attendance_status_restore,
            crate::cmd::app_info::app_info,
            crate::cmd::app_paths::root_dir,
            crate::cmd::app_paths::config_dir,
            crate::cmd::app_paths::data_dir,
            crate::cmd::app_paths::cache_dir,
            crate::cmd::app_paths::logs_dir,
            crate::cmd::app_paths::temp_dir,
            crate::cmd::app_paths::webview2_dir,
            crate::cmd::app_paths::resources_dir,
            crate::cmd::app_paths::app_form,
            crate::cmd::app_paths::is_customized_dir,
            crate::cmd::identity::identity_get,
            crate::cmd::identity::identity_reset,
            crate::cmd::help::help_load_markdown,
            crate::cmd::help::help_load_readme,
            crate::cmd::help::help_load_license,
            crate::cmd::help::help_load_changelog,
            crate::cmd::help::help_load_release_notes,
            crate::cmd::student::student_list,
            crate::cmd::student::student_list_deleted,
            crate::cmd::student::student_single_create,
            crate::cmd::student::student_single_update,
            crate::cmd::student::student_batch_delete,
            crate::cmd::student::student_batch_restore,
            crate::cmd::student::student_batch_set_class,
            crate::cmd::class::class_list,
            crate::cmd::class::class_create,
            crate::cmd::class::class_update,
            crate::cmd::class::class_archive,
            crate::cmd::class::class_restore,
            crate::cmd::class::class_delete,
            crate::cmd::tag::tag_list,
            crate::cmd::tag::tag_create,
            crate::cmd::tag::tag_update,
            crate::cmd::tag::tag_delete,
            crate::cmd::tag::student_tag_list,
            crate::cmd::tag::student_tag_apply,
            crate::cmd::record::record_list,
            crate::cmd::record::record_batch_update,
            crate::cmd::record::record_batch_update_attendance_status,
            crate::cmd::record::record_batch_update_remark,
            crate::cmd::record::record_get_by_student_nos,
            crate::cmd::rollcall::rollcall_roster,
            crate::cmd::rollcall::rollcall_draw,
            crate::cmd::rollcall::rollcall_reset_called,
            crate::cmd::import::preview_excel,
            crate::cmd::import::plan_import,
            crate::cmd::import::import_excel,
            crate::cmd::logger::logger_trace,
            crate::cmd::logger::logger_debug,
            crate::cmd::logger::logger_info,
            crate::cmd::logger::logger_warn,
            crate::cmd::logger::logger_error,
            crate::cmd::logger::logger_write,
            crate::cmd::logger::logger_set_level,
            crate::cmd::export::student_export,
            crate::cmd::export::record_export,
            crate::cmd::tts::tts_cloud_model,
            crate::cmd::windows::windows_app_open,
            crate::cmd::windows::windows_help_open,
            crate::cmd::nav::nav_open,
            crate::cmd::nav::nav_take_pending,
            crate::cmd::process::process_exit,
            crate::cmd::updater::updater_check,
            crate::cmd::updater::updater_download,
            crate::cmd::updater::updater_cancel,
            crate::cmd::updater::updater_install,
            crate::cmd::updater::updater_current_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Tauri setup 钩子，创建主窗口并异步执行启动初始化
fn init(app: &mut tauri::App, launch: Launch) -> Result<(), Box<dyn std::error::Error>> {
    shutdown_hooks::install_interrupt_handler();

    // 同步段，日志与本机身份必须在窗口存在之前就位
    bootstrap::prepare(&launch);

    // 更新残留与 WebView2 缓存回收都必须在窗口创建之前
    updater::retention::run(&app.package_info().version);
    cache::retention::prune();

    let handle = app.handle().clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = bootstrap::init().await {
            bootstrap::show_fatal_error(&handle, e);
            return;
        }

        // 初始化完成后再开窗：命令一旦可用就会查库，不能让它跑在迁移之前。
        let window_handle = handle.clone();
        if let Err(e) = handle.run_on_main_thread(move || {
            if let Err(e) = app_window::open(&window_handle) {
                bootstrap::show_fatal_error(&window_handle, e);
            }
        }) {
            bootstrap::show_fatal_error(&handle, e.into());
        }
    });

    Ok(())
}
