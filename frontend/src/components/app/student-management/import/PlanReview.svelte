<script lang="ts">
  import type {ImportChoices, ImportPlan} from "$types";
  import {
    conflictRows,
    defaultPlanTab,
    fixRows,
    PLAN_TAB_LABEL,
    PLAN_TAB_ORDER,
    type PlanTab,
    planTabs,
    skippedRows,
  } from "./plan-meta";
  import ConflictTable from "./ConflictTable.svelte";
  import FixTable from "./FixTable.svelte";
  import NameGroups from "./NameGroups.svelte";
  import PlanTable from "./PlanTable.svelte";

  let {
    plan,
    choices,
    disabled,
    onOverwrite,
    onAdopt,
  }: {
    plan: ImportPlan;
    choices: ImportChoices;
    disabled: boolean;
    onOverwrite: (studentNo: string, overwrite: boolean) => void;
    onAdopt: (studentNo: string, name: string) => void;
  } = $props();

  let stats = $derived(planTabs(plan, choices));
  let visibleTabs = $derived(PLAN_TAB_ORDER.filter((tab) => stats[tab].visible));
  let fallback = $derived(defaultPlanTab(stats));
  let picked = $state<PlanTab | null>(null);
  /**
   * 选中的那一页如果已经被处理完（选项卡随之消失），自动让位给新的默认页；
   * 否则用户会停在一张空白页上，看不出刚才那一下发生了什么
   */
  let active = $derived(picked !== null && visibleTabs.includes(picked) ? picked : fallback);

  let fix = $derived(fixRows(plan));
  let conflicts = $derived(conflictRows(plan));
  let skipped = $derived(skippedRows(plan));

  function onTabKeydown(event: KeyboardEvent, tab: PlanTab) {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    const offset = event.key === "ArrowRight" ? 1 : -1;
    const index = visibleTabs.indexOf(tab);
    const next = visibleTabs[(index + offset + visibleTabs.length) % visibleTabs.length];
    picked = next;
    document.getElementById(`plan-tab-${next}`)?.focus();
  }
</script>

<div class="plan-review">
  <div class="tabs" role="tablist" aria-label="导入清单分类">
    {#each visibleTabs as tab (tab)}
      <button
        type="button"
        role="tab"
        id="plan-tab-{tab}"
        class="tab"
        aria-selected={active === tab}
        aria-controls="plan-panel-{tab}"
        onclick={() => (picked = tab)}
        onkeydown={(event) => onTabKeydown(event, tab)}
      >
        <span>{PLAN_TAB_LABEL[tab]}</span>
        {#if tab === "skipped" || tab === "overview"}
          <span class="tab-rows">{stats[tab].rows} 行</span>
        {:else}
          <span class="tab-count" class:danger={tab === "fix"} class:zero={stats[tab].pending === 0}>
            {stats[tab].done} / {stats[tab].pending + stats[tab].done}
          </span>
        {/if}
      </button>
    {/each}
  </div>

  {#each visibleTabs as tab (tab)}
    <div class="panel" id="plan-panel-{tab}" role="tabpanel" aria-labelledby="plan-tab-{tab}" hidden={active !== tab}>
      <header class="panel-head">
        <div class="panel-text">
          {#if tab === "fix"}
            <h2>这份 Excel 有 {stats.fix.pending} 行不能导入</h2>
            <p>请返回修改 Excel 或学生名单，然后回到重新导入并生成清单。</p>
          {:else if tab === "conflict"}
            <h2>已删除但无法自动恢复</h2>
            <p>本地已存在处于被删除状态的学号相同的学生，但新学生的姓名与被删除的不一致，无法自动恢复。</p>
            <p>「覆盖并恢复」使用文件中的姓名重新导入，原学生信息被覆盖；「保留原记录」保持先前学生信息及删除状态。</p>
          {:else if tab === "names"}
            <h2>多个学生拥有相同学号</h2>
            <p>一个学号唯一对应一个姓名，学号不可重复。</p>
          {:else if tab === "skipped"}
            <h2>这些行被跳过</h2>
            <p>本地已有同名学生、文件里重复、姓名没被采纳，或选择了保留原记录。</p>
          {:else}
            <h2>共 {stats.overview.rows} 行</h2>
            <p>所有学生的全部处理结果。</p>
          {/if}
        </div>
      </header>

      <div class="panel-body">
        {#if tab === "fix"}
          <FixTable rows={fix} />
        {:else if tab === "conflict"}
          <ConflictTable rows={conflicts} {disabled} {onOverwrite} />
        {:else if tab === "names"}
          <NameGroups conflicts={plan.name_conflicts} chosen={choices.adopt} {disabled} {onAdopt} />
        {:else if tab === "skipped"}
          <PlanTable rows={skipped} />
        {:else}
          <PlanTable rows={plan.rows} summary />
        {/if}
      </div>
    </div>
  {/each}
</div>

<style>
  .plan-review {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  /* 选项卡：文字 + 计数，不加底色块；选中态靠颜色和下划线，触屏上也点得准 */
  .tabs {
    flex: none;
    display: flex;
    align-items: stretch;
    gap: var(--space-xxs);
    padding: 0 var(--space-xs);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
    overflow-x: auto;
    overflow-y: hidden;
  }

  .tab {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    min-height: 2.5rem;
    margin-bottom: calc(-1 * var(--border-size-xxs));
    padding: var(--space-xs) var(--space-sm);
    border: none;
    border-bottom: var(--border-size-xs) solid transparent;
    background: transparent;
    color: var(--text-color-secondary);
    font-family: inherit;
    font-size: var(--font-size-sm);
    white-space: nowrap;
    cursor: pointer;
    transition:
      color var(--transition-duration-fast) var(--transition-ease),
      background-color var(--transition-duration-fast) var(--transition-ease);
  }

  .tab:hover {
    color: var(--text-color-primary);
    background: var(--color-hover);
  }

  .tab[aria-selected="true"] {
    color: var(--color-primary);
    border-bottom-color: var(--color-primary);
    background: transparent;
    font-weight: var(--font-weight-bold);
  }

  .tab:focus-visible {
    outline: var(--border-size-xs) solid var(--color-focus);
    outline-offset: calc(-1 * var(--border-size-xs));
  }

  /* 「问题条数」：还要处理几件 */
  .tab-count {
    min-width: 1.125rem;
    height: 1.0625rem;
    padding: 0 var(--space-xxs);
    border-radius: var(--radius-round);
    background: color-mix(in srgb, var(--color-warn) 18%, var(--color-page));
    color: var(--text-color-primary);
    font-size: var(--font-size-xxs);
    font-weight: var(--font-weight-bold);
    line-height: 1.0625rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }

  .tab-count.danger {
    background: color-mix(in srgb, var(--color-error) 14%, var(--color-page));
    color: var(--color-error);
  }

  /* 已经处理完但这一页还在：数字退成灰的，别再抢注意力 */
  .tab-count.zero {
    background: color-mix(in srgb, var(--gray-6) 12%, var(--color-page));
    color: var(--text-color-secondary);
  }

  .tab-rows {
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-regular);
  }

  .panel {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-xs) var(--space-xs);
    overflow: hidden;
  }

  .panel[hidden] {
    display: none;
  }

  .panel-head {
    flex: none;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-md);
    flex-wrap: wrap;
  }

  .panel-text {
    min-width: 0;
  }

  .panel-head h2 {
    margin: 0;
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-bold);
    color: var(--text-color-primary);
  }

  .panel-head p {
    margin: var(--space-xxs) 0 0;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }

  .panel-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
</style>
