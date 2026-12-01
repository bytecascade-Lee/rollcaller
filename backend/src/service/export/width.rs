//! 导出列宽估算。
//!
//! xlsx 格式不保存「自动列宽」状态，Excel 打开时不会重算，所以列宽只能在写文件时算死。
//! `rust_xlsxwriter` 的 `Worksheet::autofit()` 因此不能直接用：它的字符宽度表
//! （`utility::pixel_width`）把所有非 ASCII 字符一律按 8 像素计，而微软雅黑 12pt 的一个
//! 汉字实际是 16 像素，中文列会被算窄近一半；那张表还是按 Calibri 11 标定的，与导出用的
//! 字体也不匹配。

use rust_xlsxwriter::{Worksheet, XlsxError};

/// 单元格左右内边距（像素）：Excel 的 5 像素 cell padding 加一点渲染余量
const CELL_PADDING: u32 = 12;

/// 全角字符相对 em 的宽度
const FULL_WIDTH_RATIO: f64 = 1.0;

/// 半角字符相对 em 的平均宽度（微软雅黑的数字约 0.55em）
const HALF_WIDTH_RATIO: f64 = 0.55;

/// 按 96 DPI 估算一段文本的显示宽度（像素），多行取最长的一行
fn text_pixels(text: &str, font_size: f64) -> u32 {
    text.lines().map(|line| line_pixels(line, font_size)).max().unwrap_or(0)
}

/// 单行文本的显示宽度（像素）
fn line_pixels(line: &str, font_size: f64) -> u32 {
    // 96 DPI 下 1pt = 4/3 px，所以 em 的像素宽度 = 字号 * 4/3
    let em = font_size * 4.0 / 3.0;
    let mut width = 0.0;
    for character in line.chars() {
        // [TODO] 使用 unicode-width 精确计算列宽
        let ratio = if character.is_ascii() {
            HALF_WIDTH_RATIO
        } else {
            FULL_WIDTH_RATIO
        };
        width += em * ratio;
    }
    width.ceil() as u32
}

/// 列宽记账器。
///
/// 宽度与写单元格解耦：先遍历数据观察每列的显示宽度，再统一写回工作表，调用方不必在
/// 写入时同步记账，也不会因为漏记某一列而错位。
pub struct ColumnWidths {
    /// 每列的宽度上限（像素）
    caps: Vec<u32>,
    /// 每列观察到的最大宽度（像素）
    pixels: Vec<u32>,
}

impl ColumnWidths {
    /// `caps` 是每列的宽度上限（像素），长度即列数；超长内容靠单元格换行显示
    pub fn new(caps: &[u32]) -> Self {
        Self {
            caps: caps.to_vec(),
            pixels: vec![0; caps.len()],
        }
    }

    /// 观察一个单元格的内容；`font_size` 是该单元格的字体磅值
    pub fn observe(&mut self, column: usize, text: &str, font_size: f64) {
        let width = text_pixels(text, font_size) + CELL_PADDING;
        let slot = &mut self.pixels[column];
        *slot = (*slot).max(width);
    }

    /// 把算出的宽度写进工作表
    pub fn apply(&self, worksheet: &mut Worksheet) -> Result<(), XlsxError> {
        for (column, pixels) in self.resolved().into_iter().enumerate() {
            worksheet.set_column_autofit_width(column as u16, pixels)?;
        }
        Ok(())
    }

    /// 每列的最终宽度（像素），已按上限截断
    fn resolved(&self) -> Vec<u32> {
        self.pixels
            .iter()
            .zip(&self.caps)
            .map(|(&pixels, &cap)| pixels.min(cap))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_width_chars_are_one_em() {
        // 12pt ⇒ em = 16px，两个汉字正好 32px
        assert_eq!(line_pixels("张三", 12.0), 32);
        assert_eq!(line_pixels("", 12.0), 0);
    }

    #[test]
    fn ascii_chars_are_narrower_than_full_width() {
        assert!(line_pixels("a", 12.0) < line_pixels("阿", 12.0));
    }

    #[test]
    fn text_pixels_uses_the_longest_line() {
        assert_eq!(text_pixels("短\n长一点的一行", 12.0), line_pixels("长一点的一行", 12.0));
    }

    #[test]
    fn observe_keeps_the_widest_cell() {
        let mut widths = ColumnWidths::new(&[200]);
        widths.observe(0, "学", 12.0);
        assert_eq!(widths.pixels[0], 16 + CELL_PADDING);
        widths.observe(0, "学号", 12.0);
        assert_eq!(widths.pixels[0], 32 + CELL_PADDING);
        // 更窄的内容不会把列宽收回去
        widths.observe(0, "学", 12.0);
        assert_eq!(widths.pixels[0], 32 + CELL_PADDING);
    }

    #[test]
    fn resolved_honours_the_cap() {
        let mut widths = ColumnWidths::new(&[100]);
        widths.observe(0, "很长很长很长很长很长很长的备注", 12.0);
        assert_eq!(widths.resolved(), vec![100]);
    }
}
