<script lang="ts">
  import {ColorUtils} from "$utils";

  /**
   * 班级图标：JetBrains 项目图标那种「带渐变底色 + 首字」的圆角方块。
   *
   * 底色就是班级色本身，只叠一层很轻的渐变与内描边，让它在页面上不像一块纯色贴纸；
   * 字色按亮度自动取黑/白。
   */
  let {
    name,
    color,
    size = 26,
    fontSize = 15,
    radius = 7,
  }: {
    name: string;
    color: string;
    size?: number;
    fontSize?: number;
    radius?: number;
  } = $props();

  const glyph = $derived(name.trim().charAt(0) || "?");
</script>

<span
  class="class-icon"
  style:width="{size}px"
  style:height="{size}px"
  style:border-radius="{radius}px"
  style:font-size="{fontSize}px"
  style:color={ColorUtils.readableTextColor(color)}
  style:background="linear-gradient(145deg, color-mix(in srgb, {color}, #fff 18%), {color})"
  aria-hidden="true"
>
  {glyph}
</span>

<style>
  .class-icon {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.14);
    font-weight: var(--font-weight-bold);
    line-height: 1;
    user-select: none;
  }
</style>
