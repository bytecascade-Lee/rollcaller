<script lang="ts">
  import {ColorUtils} from "$utils";

  /**
   * 标签的唯一视觉载体：出勤状态 badge 的圆角，不用胶囊。
   *
   * 未选中：默认背景 + 标签色文字；选中：标签色背景 + 自动黑/白字。
   * 传入 `onselect` 才是可点击控件，否则是只读展示。
   */
  let {
    name,
    color,
    selected = true,
    disabled = false,
    selectedText,
    onselect,
  }: {
    name: string;
    color: string;
    selected?: boolean;
    disabled?: boolean;
    /** 选中态文字色；不传时按底色自动取黑/白 */
    selectedText?: string;
    onselect?: () => void;
  } = $props();

  /** 含中文按 4 字截断，纯西文按 8 字截断；完整名称留在 title 里 */
  const label = $derived.by(() => {
    const chars = [...name];
    const wide = /[\u3400-\u9fff\uf900-\ufaff]/.test(name);
    const max = wide ? 4 : 8;
    return chars.length > max ? `${chars.slice(0, max).join("")}…` : name;
  });
</script>

{#if onselect}
  <button
    aria-pressed={selected}
    class="tag-badge action"
    class:on={selected}
    {disabled}
    onclick={onselect}
    style:--tag-color={color}
    style:--tag-text={selectedText ?? ColorUtils.readableTextColor(color)}
    title={name}
    type="button"
  >
    <span class="label">{label}</span>
  </button>
{:else}
  <span
    class="tag-badge"
    class:on={selected}
    style:--tag-color={color}
    style:--tag-text={ColorUtils.readableTextColor(color)}
    title={name}
  >
    <span class="label">{label}</span>
  </span>
{/if}

<style>
  .tag-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    max-width: 100%;
    padding: 2px var(--space-xs);
    border: none;
    border-radius: var(--radius-md);
    background: var(--color-page);
    color: var(--tag-color);
    font-family: inherit;
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-regular);
    line-height: 1.5;
    white-space: nowrap;
    user-select: none;
  }

  .tag-badge.on {
    background: var(--tag-color);
    color: var(--tag-text);
  }

  .tag-badge.action {
    cursor: pointer;
  }

  .tag-badge.action:hover {
    filter: brightness(0.96);
  }

  .tag-badge:disabled {
    filter: none;
    opacity: 0.45;
    cursor: default;
  }

  .label {
    max-width: 5em;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
