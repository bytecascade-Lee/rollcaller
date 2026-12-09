//! 环境变量读取

/// 读取非空值，首尾空白去掉后为空视为未设置
pub fn value(name: &str) -> Option<String> {
    let raw = std::env::var_os(name)?;
    let text = raw.to_string_lossy();
    let trimmed = text.trim();
    (!trimmed.is_empty()).then_some(trimmed.to_owned())
}

/// 真值判定：未设置 / 空串 / `0` / `false` / `off` / `no` / `not` 为假，其余一律为真
pub fn flag(name: &str) -> bool {
    value(name).is_some_and(|raw| is_truthy(&raw))
}

/// [`flag`] 的纯函数部分
fn is_truthy(raw: &str) -> bool {
    !matches!(
        raw.trim().to_ascii_lowercase().as_str(),
        "" | "0" | "false" | "off" | "no" | "not"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falsy_values_are_false() {
        for raw in ["", "   ", "0", "false", "FALSE", " off ", "Off", "no", "NO", "not", "nOt"] {
            assert!(!is_truthy(raw), "{raw:?} 应判定为关闭");
        }
    }

    #[test]
    fn anything_else_is_truthy() {
        for raw in ["1", "true", "ON", "yes", "abc", " 1 ", "0x0"] {
            assert!(is_truthy(raw), "{raw:?} 应判定为开启");
        }
    }
}
