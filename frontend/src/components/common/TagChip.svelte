<script lang="ts">
  /** 标签的只读展示：色点 + 名称，与 ClassChip 同一套「颜色只由点承载」的约定 */
  let {name, color}: {name: string; color: string} = $props();
</script>

<span class="tag-chip" title={name}>
  <span class="dot" style:background={color} aria-hidden="true"></span>
  <span class="label">{name}</span>
</span>

<style>
  .tag-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    max-width: 9rem;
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
</style>
