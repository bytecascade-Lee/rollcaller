//! 图形界面的启动上下文

use std::ffi::OsString;

/// 图形界面启动参数
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    /// `--` 之后的参数
    ///
    /// 更新重启时由 NSIS 逐项转义转发，忽略未知项
    pub inherited: Vec<OsString>,
}
