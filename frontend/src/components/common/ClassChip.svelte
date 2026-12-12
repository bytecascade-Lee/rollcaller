<script lang="ts">
  /**
   * 班级标签
   *
   * 只用一个色点：主色直接当文字色在深色主题下对比度不保，底色又会破坏「无界感」。
   * 色点是唯一承载颜色的地方，文字永远用内容色。
   */
  let {name, color}: {name: string; color: string} = $props();
</script>

{#if name.trim() !== ""}
  <span class="class-chip" title={name}>
    <span class="dot" style:background={color} aria-hidden="true"></span>
    <span class="label">{name}</span>
  </span>
{:else}
  <span class="placeholder">—</span>
{/if}

<style>
  .class-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    max-width: 11rem;
    min-width: 0;
  }

  .dot {
    flex: none;
    width: 6px;
    height: 6px;
    border-radius: var(--radius-round);
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .placeholder {
    color: var(--text-color-placeholder);
  }
</style>
