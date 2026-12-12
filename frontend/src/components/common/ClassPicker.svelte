<script lang="ts">
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import {classStore} from "$stores/classStore.svelte";

  /**
   * 班级单选器：只有图标，没有下拉框。
   *
   * 当前班级若已归档也要显示出来，否则用户改其他字段时会被迫换班。
   */
  let {
    value,
    onselect,
    disabled = false,
    size = 28,
  }: {
    value: number | null;
    onselect: (id: number) => void;
    disabled?: boolean;
    size?: number;
  } = $props();

  const options = $derived.by(() => {
    const active = classStore.active;
    if (value == null || active.some((row) => Number(row.id) === value)) return active;
    const archived = classStore.get(value);
    return archived ? [archived, ...active] : active;
  });
</script>

<div class="class-picker" role="group" aria-label="班级">
  {#if options.length === 0}
    <span class="muted">暂无班级</span>
  {:else}
    {#each options as row (row.id)}
      {@const id = Number(row.id)}
      {@const on = id === value}
      <button
        aria-label={classStore.displayName(row)}
        aria-pressed={on}
        class="class-option"
        class:on
        {disabled}
        onclick={() => onselect(id)}
        title={classStore.displayName(row)}
        type="button"
      >
        <ClassIcon
          color={row.color}
          fontSize={size * 0.52}
          name={classStore.displayName(row)}
          radius={size * 0.26}
          selected={on}
          {size}
        />
      </button>
    {/each}
  {/if}
</div>

<style>
  .class-picker {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-xs);
    min-height: var(--control-h);
    align-items: center;
  }

  .class-option {
    display: inline-flex;
    padding: 0;
    border: none;
    border-radius: var(--radius-md);
    background: none;
    cursor: pointer;
  }

  .class-option:disabled {
    cursor: default;
    opacity: 0.45;
  }

  .class-option:not(:disabled):hover {
    filter: brightness(0.94);
  }

  .class-option:focus-visible {
    outline: 2px solid var(--color-primary);
    outline-offset: 2px;
  }

  .muted {
    color: var(--text-color-placeholder);
    font-size: var(--font-size-sm);
  }
</style>
