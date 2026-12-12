<script lang="ts">
  import TagBadge from "$components/common/TagBadge.svelte";
  import {tagStore} from "$stores/tagStore.svelte";

  /** 标签多选器：整枚 badge 可点，没有额外复选框 */
  let {
    selected,
    ontoggle,
    disabled = false,
    emptyText = "还没有标签",
  }: {
    selected: ReadonlySet<number>;
    ontoggle: (id: number) => void;
    disabled?: boolean;
    emptyText?: string;
  } = $props();
</script>

<div class="tag-picker" role="group" aria-label="标签">
  {#if tagStore.tags.length === 0}
    <span class="muted">{emptyText}</span>
  {:else}
    {#each tagStore.tags as tag (tag.id)}
      {@const id = Number(tag.id)}
      <TagBadge
        color={tag.color}
        {disabled}
        name={tag.name}
        onselect={() => ontoggle(id)}
        selected={selected.has(id)}
        selectedText="#fff"
      />
    {/each}
  {/if}
</div>

<style>
  .tag-picker {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-xxs);
    min-height: var(--control-h);
  }

  .muted {
    color: var(--text-color-placeholder);
    font-size: var(--font-size-sm);
  }
</style>
