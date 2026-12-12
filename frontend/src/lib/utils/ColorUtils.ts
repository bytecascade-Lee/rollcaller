/** 班级 / 标签新建时的默认配色，与后端 `service/class.rs` 的调色板同源 */
export const PALETTE = [
  "#e8590c",
  "#1971c2",
  "#2f9e44",
  "#9c36b5",
  "#c2255c",
  "#0c8599",
  "#e67700",
  "#495057",
] as const;

/** 按序号轮换调色板；负数也能安全取模 */
export function paletteColor(index: number): string {
  const n = PALETTE.length;
  return PALETTE[((index % n) + n) % n];
}

/** 解析 `#rgb` / `#rrggbb`，认不出就返回 null */
function parseHex(hex: string): [number, number, number] | null {
  const value = hex.trim().replace(/^#/, "");
  const full =
    value.length === 3
      ? value
          .split("")
          .map((char) => char + char)
          .join("")
      : value;
  if (!/^[0-9a-fA-F]{6}$/.test(full)) return null;
  return [parseInt(full.slice(0, 2), 16), parseInt(full.slice(2, 4), 16), parseInt(full.slice(4, 6), 16)];
}

/**
 * 图标上文字的颜色：按相对亮度选黑或白。
 *
 * 班级色来自用户取色器，浅色底上写白字会糊成一片；这里只做一次简单判断，
 * 不追求 WCAG 精确对比度，够让首字在任意底色上可读即可。
 */
export function readableTextColor(hex: string): string {
  const rgb = parseHex(hex);
  if (rgb === null) return "#ffffff";
  const [r, g, b] = rgb.map((channel) => {
    const c = channel / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  const luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
  return luminance > 0.55 ? "#1f2328" : "#ffffff";
}
