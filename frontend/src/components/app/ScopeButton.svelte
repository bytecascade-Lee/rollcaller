<script lang="ts">
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import {clickOutside} from "$actions";
  import {classStore} from "$stores/classStore.svelte";
  import {studentStore} from "$stores/studentStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {rollcallEngine} from "$services/RollcallEngine.svelte";
  import {CheckIcon, SquaresFourIcon} from "phosphor-svelte";

  let open = $state(false);
  /** 触发按钮兼作 clickOutside 的排除项 */
  let trigger = $state<HTMLButtonElement | null>(null);
  let popoverStyle = $state("");

  const classCounts = $derived.by(() => {
    const counts = new Map<number, number>();
    for (const student of studentStore.students) {
      const id = Number(student.class_id);
      counts.set(id, (counts.get(id) ?? 0) + 1);
    }
    return counts;
  });

  const selectedClasses = $derived(classStore.active.filter((row) => scopeStore.classIds.includes(Number(row.id))));
  const selectedTags = $derived(tagStore.tags.filter((row) => scopeStore.tagIds.includes(Number(row.id))));
  const shownClasses = $derived(selectedClasses.slice(0, 2));
  const moreClasses = $derived(Math.max(0, selectedClasses.length - 2));

  /**
   * 按钮里的标签圆点：一行 3 枚、最多两行（6 枚）。
   * 第 7 枚起把最后一枚换成灰点，表示「还有」——7px 的数字在 48px 侧栏里等于没写。
   */
  const dotColors = $derived.by<Array<string | null>>(() => {
    const colors = selectedTags.map((row) => row.color);
    if (colors.length <= 6) return colors;
    return [...colors.slice(0, 5), null];
  });

  const summary = $derived.by(() => {
    const names = scopeStore.isAllClasses
      ? "全部班级"
      : selectedClasses.length > 0
        ? selectedClasses.map((row) => classStore.displayName(row)).join("、")
        : "全部班级";
    const tagPart = selectedTags.length > 0 ? `，${selectedTags.length} 个标签` : "";
    return `筛选范围：${names}${tagPart}`;
  });

  function refreshPosition() {
    if (!trigger) return;
    const rect = trigger.getBoundingClientRect();
    const bottom = Math.max(8, window.innerHeight - rect.bottom);
    popoverStyle = `left: ${Math.round(rect.right + 8)}px; bottom: ${Math.round(bottom)}px`;
  }

  function close() {
    open = false;
  }

  function toggle() {
    if (rollcallEngine.isRolling) return;
    if (open) {
      close();
      return;
    }
    if (!classStore.loadedOnce) void classStore.load();
    if (!tagStore.loadedOnce) void tagStore.load();
    refreshPosition();
    open = true;
  }

  function chooseAll() {
    scopeStore.allClasses();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && open) close();
  }
</script>

<svelte:window onkeydown={onKeydown} onresize={() => open && refreshPosition()} />

<div class="entry">
  <button
    aria-expanded={open}
    aria-haspopup="dialog"
    aria-label={summary}
    bind:this={trigger}
    class="nav-icon action scope-button"
    disabled={rollcallEngine.isRolling}
    onclick={toggle}
    title={rollcallEngine.isRolling ? "点名进行中，不能调整范围" : summary}
  >
    <span class="glyph">
      {#if scopeStore.isAllClasses || shownClasses.length === 0}
        <SquaresFourIcon size="26" weight="duotone" />
      {:else if shownClasses.length === 1}
        <ClassIcon
          color={shownClasses[0].color}
          fontSize={15}
          name={classStore.displayName(shownClasses[0])}
          size={26}
        />
      {:else}
        {#each shownClasses as row, index (row.id)}
          <span class="stacked" class:front={index === 0}>
            <ClassIcon color={row.color} fontSize={13} name={classStore.displayName(row)} radius={6} size={22} />
          </span>
        {/each}
        {#if moreClasses > 0}
          <span class="more">+{moreClasses}</span>
        {/if}
      {/if}
    </span>
    {#if dotColors.length > 0}
      <span class="dots" aria-hidden="true" title={selectedTags.map((row) => row.name).join("、")}>
        {#each dotColors as color, index (index)}
          <span class="dot" class:unknown={color === null} style:background={color ?? "var(--text-color-disabled)"}
          ></span>
        {/each}
      </span>
    {/if}
  </button>

  {#if open}
    <div
      class="popover scope-popover"
      style={popoverStyle}
      use:clickOutside={{callback: close, exclude: trigger ?? undefined}}
    >
      <div class="scope-head">
        <span class="text-title">筛选范围</span>
        <span class="scope-hint">点即生效</span>
      </div>

      <div class="scope-body">
        <div class="scope-col class-col">
          <span class="col-title">班级</span>
          <div class="list">
            <label class="class-row">
              <input type="checkbox" checked={scopeStore.isAllClasses} onchange={chooseAll} />
              <SquaresFourIcon size="20" weight="duotone" />
              <span class="class-name">全部班级</span>
              <span class="class-count">{studentStore.students.length}</span>
            </label>
            {#each classStore.active as row (row.id)}
              <label class="class-row">
                <input
                  type="checkbox"
                  checked={scopeStore.classIds.includes(Number(row.id))}
                  onchange={() => scopeStore.toggleClass(row.id)}
                />
                <ClassIcon color={row.color} fontSize={12} name={classStore.displayName(row)} radius={5} size={20} />
                <span class="class-name" title={classStore.displayName(row)}>{classStore.displayName(row)}</span>
                <span class="class-count">{classCounts.get(Number(row.id)) ?? 0}</span>
              </label>
            {/each}
          </div>
        </div>

        <div class="scope-col tag-col">
          <span class="col-title">
            标签
            <span class="col-note">同时命中</span>
          </span>
          <div class="list tag-list">
            {#if tagStore.tags.length === 0}
              <p class="empty-hint">
                还没有标签
                <span>标签用于跨班聚合，只影响点名范围。</span>
              </p>
            {:else}
              {#each tagStore.tags as row (row.id)}
                {@const on = scopeStore.tagIds.includes(Number(row.id))}
                <button
                  aria-pressed={on}
                  class="tag-chip"
                  class:on
                  onclick={() => scopeStore.toggleTag(row.id)}
                  type="button"
                >
                  <span class="tag-dot" style:background={row.color} aria-hidden="true"></span>
                  <span>{row.name}</span>
                  {#if on}<CheckIcon size="12" weight="bold" />{/if}
                </button>
              {/each}
            {/if}
          </div>
        </div>
      </div>

      <div class="button-group scope-foot">
        <button class="button yes" onclick={close} type="button">完成</button>
      </div>
    </div>
  {/if}
</div>

<style>
  .entry {
    position: relative;
  }

  /* 40×44 的动作按钮：宽度取满侧栏内宽（48 − 左右 padding 各 4），高度容纳图标 + 两行圆点 */
  .scope-button {
    width: 40px;
    height: 44px;
    aspect-ratio: auto;
    flex-direction: column;
    gap: 2px;
    overflow: visible;
  }

  .glyph {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 40px;
    height: 26px;
  }

  .stacked {
    display: flex;
    margin-left: -4px;
    border-radius: 6px;
    box-shadow: 0 0 0 1.5px var(--color-page);
  }

  .stacked:first-child {
    margin-left: 0;
  }

  .stacked.front {
    position: relative;
    z-index: 1;
  }

  .more {
    position: absolute;
    right: -1px;
    bottom: -2px;
    min-width: 13px;
    height: 12px;
    padding: 0 2px;
    border-radius: var(--radius-sm);
    background: var(--text-color-secondary);
    color: var(--color-page);
    font-size: 9px;
    font-weight: var(--font-weight-bold);
    line-height: 12px;
    text-align: center;
    pointer-events: none;
  }

  .dots {
    display: grid;
    grid-template-columns: repeat(3, 6px);
    gap: 2px 3px;
    justify-content: center;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-round);
  }

  .dot.unknown {
    opacity: 0.75;
  }

  /* 浮层：整块不滚，两栏各自滚 */
  .scope-popover {
    width: 34rem;
    max-width: min(90vw, 34rem);
    max-height: min(70vh, 560px);
    overflow: hidden;
  }

  .scope-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-xs);
  }

  .scope-hint {
    font-size: var(--font-size-xs);
    color: var(--text-color-placeholder);
  }

  .scope-body {
    display: flex;
    flex: 1;
    gap: var(--space-sm);
    min-height: 0;
  }

  .scope-col {
    display: flex;
    flex-direction: column;
    gap: var(--space-xxs);
    min-height: 0;
  }

  .class-col {
    flex: 0 0 12rem;
  }

  .tag-col {
    flex: 1;
    min-width: 0;
  }

  .col-title {
    display: flex;
    align-items: baseline;
    gap: var(--space-xxs);
    padding-bottom: var(--space-xxs);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
  }

  .col-note {
    font-weight: var(--font-weight-regular);
    color: var(--text-color-placeholder);
  }

  .list {
    flex: 1;
    min-height: 0;
    padding-right: var(--space-xxs);
    overflow-y: auto;
  }

  .class-row {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-xxs) 0;
    border-radius: var(--radius-sm);
    color: var(--text-color-content);
    font-size: var(--font-size-sm);
    cursor: pointer;
  }

  .class-row:hover {
    background: var(--color-hover);
  }

  .class-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .class-count {
    flex: none;
    color: var(--text-color-placeholder);
    font-size: var(--font-size-xs);
    font-variant-numeric: tabular-nums;
  }

  .tag-list {
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
    gap: var(--space-xxs);
  }

  .tag-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    padding: 3px var(--space-xs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-round);
    background: transparent;
    color: var(--text-color-content);
    font-family: inherit;
    font-size: var(--font-size-xs);
    cursor: pointer;
    transition:
      background-color var(--transition-duration-fast) var(--transition-ease-in),
      border-color var(--transition-duration-fast) var(--transition-ease-in),
      color var(--transition-duration-fast) var(--transition-ease-in);
  }

  .tag-chip:hover {
    border-color: var(--color-primary);
  }

  .tag-chip.on {
    border-color: var(--color-primary);
    background: var(--color-primary);
    color: var(--color-page);
  }

  .tag-dot {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-round);
  }

  .empty-hint {
    margin: var(--space-xs) 0 0;
    color: var(--text-color-secondary);
    font-size: var(--font-size-sm);
  }

  .empty-hint span {
    display: block;
    margin-top: var(--space-xxs);
    color: var(--text-color-placeholder);
    font-size: var(--font-size-xs);
  }

  .scope-foot {
    padding-top: var(--space-xxs);
  }
</style>
