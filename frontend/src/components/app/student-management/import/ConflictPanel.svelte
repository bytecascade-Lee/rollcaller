<script lang="ts">
  import type {ImportChoices, ImportPlan, PlanRow} from "$types";
  import {CheckIcon, InfoIcon, WarningCircleIcon, XIcon} from "phosphor-svelte";

  let {
    plan,
    choices,
    disabled,
    onOverwrite,
    onOverwriteAll,
    onAdopt,
    onGiveUp,
  }: {
    plan: ImportPlan;
    choices: ImportChoices;
    disabled: boolean;
    onOverwrite: (studentNo: string, overwrite: boolean) => void;
    onOverwriteAll: (overwrite: boolean) => void;
    onAdopt: (studentNo: string, name: string) => void;
    onGiveUp: () => void;
  } = $props();

  // 只有"人能拍板"的两类进本面板：学号被活跃记录占用、学号为空，都只能离开本页处理，
  // 它们已经在清单里标红，这里不再重复列一遍
  let divergents = $derived(plan.name_conflicts);
  let decisions = $derived(plan.rows.filter((row: PlanRow) => row.action === "Decide"));
  let hasWork = $derived(divergents.length > 0 || decisions.length > 0);
</script>

{#if hasWork}
  <div class="decide-panel">
    <div class="decide-head">
      <div class="decide-title">
        <WarningCircleIcon size={22} />
        <p>有 {divergents.length + decisions.length} 处需要你决策，也可以放弃返回修改 Excel</p>
      </div>
      {#if decisions.length > 0}
        <div class="decide-all-group">
          <button type="button" class="button error" {disabled} onclick={() => onOverwriteAll(true)}>全部覆写</button>
          <button type="button" class="button warn" {disabled} onclick={() => onOverwriteAll(false)}>全部保留</button>
        </div>
      {/if}
    </div>

    {#if divergents.length > 0}
      <div class="decide-group">
        <div class="group-head">
          <InfoIcon size={16} />
          <span>同一学号出现多个姓名，只能保留一个</span>
        </div>
        {#each divergents as conflict (conflict.student_no)}
          <div class="conflict">
            <span class="conflict-no">{conflict.student_no}</span>
            <div class="conflict-actions">
              {#each conflict.candidates as candidate (candidate.name)}
                <button
                  type="button"
                  class="button"
                  class:chosen={choices.adopt[conflict.student_no] === candidate.name}
                  {disabled}
                  onclick={() => onAdopt(conflict.student_no, candidate.name)}
                >
                  <CheckIcon size={15} />
                  {candidate.name}
                  <span class="row-hint">第 {candidate.row_nos.join("、")} 行</span>
                </button>
              {/each}
            </div>
          </div>
        {/each}
      </div>
    {/if}

    {#if decisions.length > 0}
      <div class="decide-group">
        <div class="group-head">
          <InfoIcon size={16} />
          <span>库中该学号已删除，但姓名不同，请选择覆写还是保留</span>
        </div>
        <!-- 窄栏里放不下四列表格：一条一行，旧名 → 新名，按钮在下面 -->
        {#each decisions as row (row.row_no)}
          <div class="decide-item">
            <div class="decide-who">
              <span class="decide-no">{row.student_no}</span>
              <span class="decide-was" title="本地原记录（已删除）">{row.existing?.name ?? "—"}</span>
              <span class="decide-arrow" aria-hidden="true">→</span>
              <span class="decide-now" title="本次文件里的姓名">{row.name}</span>
            </div>
            <div class="decide-actions">
              <button
                type="button"
                class="button error"
                class:chosen={choices.overwrite[row.student_no] === true}
                {disabled}
                onclick={() => onOverwrite(row.student_no, true)}
              >
                <CheckIcon size={15} />
                覆盖并恢复
              </button>
              <button
                type="button"
                class="button warn"
                class:chosen={choices.overwrite[row.student_no] === false}
                {disabled}
                onclick={() => onOverwrite(row.student_no, false)}
              >
                <XIcon size={15} />
                保留原记录
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}

    <div class="decide-foot">
      <button type="button" class="button" onclick={onGiveUp}>放弃选择，去修改 Excel</button>
    </div>
  </div>
{/if}

<style>
  .decide-panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    padding: var(--space-md);
    border: var(--border-size-xxs) solid color-mix(in srgb, var(--color-warn) 45%, var(--border-color-3));
    border-radius: var(--radius-md);
    background: color-mix(in srgb, var(--color-warn) 7%, var(--color-page));
  }

  .decide-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-md);
    flex-wrap: wrap;
  }

  .decide-title {
    display: flex;
    align-items: flex-start;
    gap: var(--space-xs);
    min-width: 0;
  }

  .decide-title p {
    margin: var(--space-xxs) 0 0;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }

  .decide-all-group {
    display: flex;
    gap: var(--space-xs);
    flex-shrink: 0;
  }

  .decide-group {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding-top: var(--space-xs);
    border-top: var(--border-size-xxs) solid var(--border-color-3);
  }

  .group-head {
    display: flex;
    align-items: center;
    gap: var(--space-xxs);
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }

  /* 姓名分歧：学号 + 一排候选 */
  .conflict {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    flex-wrap: wrap;
  }

  .conflict-no {
    min-width: 6rem;
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-medium);
  }

  .conflict-actions {
    display: flex;
    gap: var(--space-xs);
    flex-wrap: wrap;
  }

  .row-hint {
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-regular);
    opacity: 0.7;
  }

  /* 一条决策：上一行是「谁 → 改成谁」，下一行是拍板按钮 */
  .decide-item {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
    padding: var(--space-xs) 0;
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
  }

  .decide-item:last-child {
    border-bottom: none;
    padding-bottom: 0;
  }

  .decide-who {
    display: flex;
    align-items: baseline;
    gap: var(--space-xs);
    min-width: 0;
    font-size: var(--font-size-sm);
  }

  .decide-no {
    flex: none;
    font-weight: var(--font-weight-medium);
    font-variant-numeric: tabular-nums;
  }

  .decide-was {
    color: var(--text-color-secondary);
    text-decoration: line-through;
    text-decoration-color: color-mix(in srgb, var(--color-error) 55%, transparent);
  }

  .decide-arrow {
    flex: none;
    color: var(--text-color-secondary);
  }

  .decide-now {
    font-weight: var(--font-weight-medium);
    color: var(--text-color-primary);
  }

  .decide-actions {
    display: flex;
    gap: var(--space-xs);
    flex-wrap: wrap;
  }

  /* 已决策的那一个：描边 + 加粗，否则看不出这一行选了哪个 */
  .decide-actions .button.chosen,
  .conflict-actions .button.chosen {
    outline: var(--border-size-xs) solid var(--color-primary);
    outline-offset: 1px;
    font-weight: var(--font-weight-bold);
  }

  .decide-foot {
    display: flex;
    justify-content: flex-end;
    padding-top: var(--space-xs);
    border-top: var(--border-size-xxs) solid var(--border-color-3);
  }
</style>
