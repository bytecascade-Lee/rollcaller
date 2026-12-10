//! 颜色值校验

use anyhow::bail;

/// 校验主色为 `#rrggbb`
pub fn ensure_hex_color(color: &str) -> anyhow::Result<&str> {
    let valid = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if valid {
        Ok(color)
    } else {
        bail!("颜色格式不合法：{color}，应为 #rrggbb 格式")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_rrggbb() {
        assert_eq!(ensure_hex_color("#000000").unwrap(), "#000000");
        assert_eq!(ensure_hex_color("#AbCdEf").unwrap(), "#AbCdEf");
    }

    #[test]
    fn rejects_everything_else() {
        for color in ["", "#", "#fff", "ffffff", "#ffffff0", "#gggggg", "#12345g"] {
            assert!(ensure_hex_color(color).is_err(), "应拒绝: {color}");
        }
    }
}
