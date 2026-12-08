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
          <span>同一学号出现多个姓名：只能留一个</span>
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
        <table class="decide-table">
          <thead>
            <tr>
              <th>学号</th>
              <th>原记录（已删除）</th>
              <th>本次姓名</th>
              <th>处理方式</th>
            </tr>
          </thead>
          <tbody>
            {#each decisions as row (row.row_no)}
              <tr>
                <td><span class="decide-no">{row.student_no}</span></td>
                <td>{row.existing?.name ?? "—"}</td>
                <td>{row.name}</td>
                <td>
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
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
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
    box-shadow: var(--shadow-sm);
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

  .decide-title strong {
    display: block;
    font-size: var(--font-size-sm);
    color: var(--text-color-primary);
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

  .decide-table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--font-size-sm);
  }

  .decide-table th,
  .decide-table td {
    padding: var(--space-xs) var(--space-sm);
    text-align: left;
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
  }

  .decide-table thead th {
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-medium);
    color: var(--text-color-secondary);
  }

  .decide-table tbody tr:last-child td {
    border-bottom: none;
  }

  .decide-table tbody tr {
    transition: background-color 100ms var(--transition-ease);
  }

  .decide-table tbody tr:hover {
    background: color-mix(in srgb, var(--gray-12) 4%, transparent);
  }

  .decide-no {
    font-weight: var(--font-weight-medium);
  }

  .decide-actions {
    display: flex;
    gap: var(--space-xs);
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
