<script lang="ts">
  import type {ImportPlan} from "$types";
  import {ROW_ACTION_META, rowNote, summarize} from "./plan-meta";

  let {plan}: {plan: ImportPlan} = $props();

  let summary = $derived(summarize(plan));
</script>

<div class="plan-area">
  <div class="summary">
    {#each summary as item (item.action)}
      <span class="chip tone-{item.tone}">
        <span class="chip-label">{item.label}</span>
        <span class="chip-count">{item.count}</span>
      </span>
    {/each}
    {#if summary.length === 0}
      <span class="text-subtitle">工作表里没有可导入的数据行</span>
    {/if}
  </div>

  {#if plan.rows.length > 0}
    <div class="plan-table-wrap">
      <table class="plan-table">
        <thead>
          <tr>
            <th class="col-rowno">行</th>
            <th>学号</th>
            <th>姓名</th>
            <th>处置</th>
            <th>说明</th>
          </tr>
        </thead>
        <tbody>
          {#each plan.rows as row (row.row_no)}
            <tr class="tone-{ROW_ACTION_META[row.action].tone}">
              <td class="col-rowno">{row.row_no}</td>
              <td>{row.student_no || "—"}</td>
              <td>{row.name || "—"}</td>
              <td>
                <span class="badge tone-{ROW_ACTION_META[row.action].tone}">
                  {ROW_ACTION_META[row.action].label}
                </span>
              </td>
              <td class="col-note">{rowNote(row)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .plan-area {
    /* 撑满左栏：摘要固定，表格吃掉剩下的高度，成为这一步唯一的滚动者 */
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  /* 摘要：一眼看出"这份名单最后会变成什么样" */
  .summary {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    flex-wrap: wrap;
    font-size: var(--font-size-xs);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    padding: var(--space-xxs) var(--space-xs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-round);
    color: var(--text-color-secondary);
  }

  .chip-label {
    font-weight: var(--font-weight-medium);
  }

  .chip-count {
    font-weight: var(--font-weight-bold);
    font-variant-numeric: tabular-nums;
  }

  .chip.tone-write {
    border-color: color-mix(in srgb, var(--color-success) 45%, transparent);
    background: color-mix(in srgb, var(--color-success) 8%, transparent);
  }

  .chip.tone-write .chip-count {
    color: var(--color-success);
  }

  .chip.tone-hold {
    border-color: color-mix(in srgb, var(--color-warn) 50%, transparent);
    background: color-mix(in srgb, var(--color-warn) 10%, transparent);
  }

  .chip.tone-hold .chip-count {
    color: var(--color-warn);
  }

  .chip.tone-block {
    border-color: color-mix(in srgb, var(--color-error) 45%, transparent);
    background: color-mix(in srgb, var(--color-error) 8%, transparent);
  }

  .chip.tone-block .chip-count {
    color: var(--color-error);
  }

  .plan-table-wrap {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    background: var(--color-page);
  }

  .plan-table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    font-size: var(--font-size-xs);
  }

  .plan-table th,
  .plan-table td {
    padding: var(--space-xs) var(--space-sm);
    border-right: var(--border-size-xxs) solid var(--border-color-3);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
    white-space: nowrap;
    text-align: left;
  }

  .plan-table th:last-child,
  .plan-table td:last-child {
    border-right: none;
  }

  .plan-table tbody tr:last-child td {
    border-bottom: none;
  }

  .plan-table thead th {
    position: sticky;
    top: 0;
    z-index: var(--layer-2);
    background: color-mix(in srgb, var(--gray-12) 5%, var(--color-page));
    color: var(--text-color-primary);
    font-weight: var(--font-weight-medium);
  }

  .plan-table th.col-rowno,
  .plan-table td.col-rowno {
    /* 行号上限是 Excel 的 1048576，七位数也不能贴边：宽度按内容给，只压左右留白 */
    width: 1%;
    padding-inline: var(--space-xxs);
    text-align: center;
    color: var(--text-color-secondary);
    font-variant-numeric: tabular-nums;
  }

  /* 说明列允许换行：它是唯一可能变长的内容，截断反而让用户找不到原因 */
  .plan-table td.col-note {
    white-space: normal;
    color: var(--text-color-secondary);
  }

  .plan-table tbody tr.tone-block td {
    background: color-mix(in srgb, var(--color-error) 5%, transparent);
  }

  .plan-table tbody tr.tone-hold td {
    background: color-mix(in srgb, var(--color-warn) 5%, transparent);
  }

  .badge {
    display: inline-block;
    padding: 0 var(--space-xs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    font-weight: var(--font-weight-medium);
    color: var(--text-color-secondary);
  }

  .badge.tone-write {
    border-color: color-mix(in srgb, var(--color-success) 45%, transparent);
    color: var(--color-success);
  }

  .badge.tone-hold {
    border-color: color-mix(in srgb, var(--color-warn) 50%, transparent);
    color: var(--color-warn);
  }

  .badge.tone-block {
    border-color: color-mix(in srgb, var(--color-error) 45%, transparent);
    color: var(--color-error);
  }
</style>
