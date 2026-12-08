<script lang="ts">
  import type {PlanRow} from "$types";
  import {ArrowDownIcon, ArrowsDownUpIcon, ArrowUpIcon} from "phosphor-svelte";
  import {actionRank, ROW_ACTION_META, rowNote, summarize} from "./plan-meta";

  let {rows, summary = false}: {rows: PlanRow[]; summary?: boolean} = $props();

  type SortKey = "row_no" | "student_no" | "name" | "action";

  const COLUMNS: {key: SortKey; label: string; cls?: string}[] = [
    {key: "row_no", label: "行号", cls: "col-rowno"},
    {key: "student_no", label: "学号"},
    {key: "name", label: "姓名"},
    {key: "action", label: "处置"},
  ];

  // 默认按行号升序，也就是文件里的顺序
  let sortKey = $state<SortKey>("row_no");
  let sortAsc = $state(true);

  let chips = $derived(summary ? summarize(rows) : []);
  let sorted = $derived.by(() => {
    const list = [...rows];
    const sign = sortAsc ? 1 : -1;
    list.sort((a, b) => sign * compareRows(a, b));
    return list;
  });

  function compareRows(a: PlanRow, b: PlanRow): number {
    switch (sortKey) {
      case "row_no":
        return a.row_no - b.row_no;
      case "student_no":
        return a.student_no.localeCompare(b.student_no, "zh-CN", {numeric: true});
      case "name":
        return a.name.localeCompare(b.name, "zh-CN");
      case "action":
        return actionRank(a.action) - actionRank(b.action);
    }
  }

  function toggle(key: SortKey) {
    if (sortKey === key) {
      sortAsc = !sortAsc;
    } else {
      sortKey = key;
      sortAsc = true;
    }
  }

  function ariaSort(key: SortKey): "ascending" | "descending" | "none" {
    if (sortKey !== key) return "none";
    return sortAsc ? "ascending" : "descending";
  }
</script>

<div class="plan-area">
  {#if summary}
    <div class="chips">
      {#each chips as item (item.action)}
        <span class="chip tone-{item.tone}">
          <span class="chip-label">{item.label}</span>
          <span class="chip-count">{item.count}</span>
        </span>
      {/each}
      {#if chips.length === 0}
        <span class="text-subtitle">工作表里没有可导入的数据行</span>
      {/if}
    </div>
  {/if}

  {#if rows.length > 0}
    <div class="table">
      <table>
        <thead>
          <tr>
            {#each COLUMNS as column (column.key)}
              <th
                class="sortable {column.cls ?? ''}"
                aria-sort={ariaSort(column.key)}
                onclick={() => toggle(column.key)}
              >
                {column.label}
                {#if sortKey === column.key}
                  {#if sortAsc}
                    <ArrowUpIcon size={14} weight="bold" color="var(--color-primary)" />
                  {:else}
                    <ArrowDownIcon size={14} weight="bold" color="var(--color-primary)" />
                  {/if}
                {:else}
                  <ArrowsDownUpIcon size={14} />
                {/if}
              </th>
            {/each}
            <th>说明</th>
          </tr>
        </thead>
        <tbody>
          {#each sorted as row (row.row_no)}
            <tr>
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
    /* 撑满面板：摘要固定，表格吃掉剩下的高度，成为这一页唯一的滚动者 */
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  /* 摘要：一眼看出"这份名单最后会变成什么样" */
  .chips {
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

  .col-rowno {
    width: 1%;
    color: var(--text-color-secondary);
    font-variant-numeric: tabular-nums;
  }

  /* 说明是唯一可能变长的列：左对齐并允许换行，别用 ellipsis 吞掉原因 */
  .col-note {
    min-width: 8rem;
    white-space: normal;
    text-align: center;
    color: var(--text-color-secondary);
  }

  .badge {
    display: inline-block;
    padding: 0 var(--space-xs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    font-size: var(--font-size-xs);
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
