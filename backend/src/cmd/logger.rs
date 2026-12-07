//! 前端日志转发

use crate::cmd::ipc_refuse;
use crate::logger::{self, LogLevel};

const WEBVIEW_TARGET: &str = "webview";

/// 前端 `console.trace`
#[tauri::command]
pub fn logger_trace(message: String, source: Option<String>) {
    emit(LogLevel::Trace, &message, source.as_deref());
}

/// 前端 `console.debug`
#[tauri::command]
pub fn logger_debug(message: String, source: Option<String>) {
    emit(LogLevel::Debug, &message, source.as_deref());
}

/// 前端 `console.info` / `console.log`
#[tauri::command]
pub fn logger_info(message: String, source: Option<String>) {
    emit(LogLevel::Info, &message, source.as_deref());
}

/// 前端 `console.warn`
#[tauri::command]
pub fn logger_warn(message: String, source: Option<String>) {
    emit(LogLevel::Warn, &message, source.as_deref());
}

/// 前端 `console.error`
#[tauri::command]
pub fn logger_error(message: String, source: Option<String>) {
    emit(LogLevel::Error, &message, source.as_deref());
}

/// 通用入口
#[tauri::command]
pub fn logger_write(level: LogLevel, message: String, source: Option<String>) {
    emit(level, &message, source.as_deref());
}

/// 运行期切换文件层日志级别
#[tauri::command]
pub fn logger_set_level(level: LogLevel) -> Result<String, String> {
    logger::set_level(level).map_err(|e| ipc_refuse("logger_set_level", e))?;
    Ok(level.to_string())
}

fn emit(level: LogLevel, message: &str, source: Option<&str>) {
    let source = source.unwrap_or_default();
    match level {
        LogLevel::Error => tracing::error!(target: WEBVIEW_TARGET, source = %source, "{message}"),
        LogLevel::Warn => tracing::warn!(target: WEBVIEW_TARGET, source = %source, "{message}"),
        LogLevel::Info => tracing::info!(target: WEBVIEW_TARGET, source = %source, "{message}"),
        LogLevel::Debug => tracing::debug!(target: WEBVIEW_TARGET, source = %source, "{message}"),
        LogLevel::Trace => tracing::trace!(target: WEBVIEW_TARGET, source = %source, "{message}"),
        LogLevel::Off => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logger::format::LogFormat;
    use std::sync::{Arc, Mutex};
    use tracing_subscriber::fmt::MakeWriter;
    use tracing_subscriber::layer::SubscriberExt;

    #[derive(Clone, Default)]
    struct Sink(Arc<Mutex<Vec<u8>>>);

    impl std::io::Write for Sink {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for Sink {
        type Writer = Sink;

        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    /// 转发的事件必须挂在自己的 target 上，正文与 JS 调用点都不能丢
    #[test]
    fn forwarded_line_carries_target_and_source() {
        let sink = Sink::default();
        let subscriber = tracing_subscriber::registry().with(
            tracing_subscriber::fmt::layer()
                .event_format(LogFormat)
                .with_ansi(false)
                .with_writer(sink.clone()),
        );

        tracing::subscriber::with_default(subscriber, || {
            emit(LogLevel::Warn, "导航尚未安装", Some("src/lib/routing/nav.ts:46"));
            emit(LogLevel::Off, "不该出现", None);
        });

        let line = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
        assert!(line.contains("[WARNING]"), "{line}");
        assert!(
            line.contains(" webview "),
            "target 应为 webview，与后端自身的 crate 名分开：{line}"
        );
        assert!(line.contains("导航尚未安装"), "正文不得被字段吞掉：{line}");
        assert!(line.contains("source=src/lib/routing/nav.ts:46"), "调用点应原样落盘：{line}");
        assert_eq!(line.lines().count(), 1, "`Off` 不产生日志：{line}");
    }
}
