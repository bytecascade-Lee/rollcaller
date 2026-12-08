<script lang="ts">
  import type {PlanRow} from "$types";
  import {ArrowDownIcon, ArrowsDownUpIcon, ArrowUpIcon} from "phosphor-svelte";

  let {rows}: {rows: PlanRow[]} = $props();

  type SortKey = "row_no" | "student_no" | "name" | "problem" | "remedy";

  const COLUMNS: {key: SortKey; label: string; cls?: string}[] = [
    {key: "row_no", label: "Excel 行号", cls: "col-rowno"},
    {key: "student_no", label: "学号"},
    {key: "name", label: "姓名"},
    {key: "problem", label: "问题"},
    {key: "remedy", label: "怎么办"},
  ];

  // 默认按 Excel 行号升序，也就是文件里的顺序
  let sortKey = $state<SortKey>("row_no");
  let sortAsc = $state(true);

  let sorted = $derived.by(() => {
    const list = [...rows];
    const sign = sortAsc ? 1 : -1;
    list.sort((a, b) => sign * compareRows(a, b));
    return list;
  });

  function problem(row: PlanRow): string {
    if (row.action === "Invalid") return "学号是空的";
    return row.existing === null ? "学号已被占用" : `学号已经属于「${row.existing.name}」`;
  }

  /** 用户下一步该去哪、做什么 */
  function remedy(row: PlanRow): string {
    if (row.action === "Invalid") return "返回 Excel 补上学号";
    return row.existing === null ? "返回学生管理处理这个学号" : `返回学生管理，改名或删除「${row.existing.name}」`;
  }

  function compareRows(a: PlanRow, b: PlanRow): number {
    switch (sortKey) {
      case "row_no":
        return a.row_no - b.row_no;
      case "student_no":
        return a.student_no.localeCompare(b.student_no, "zh-CN", {numeric: true});
      case "name":
        return a.name.localeCompare(b.name, "zh-CN");
      case "problem":
        return problem(a).localeCompare(problem(b), "zh-CN");
      case "remedy":
        return remedy(a).localeCompare(remedy(b), "zh-CN");
    }
  }

  function sort(key: SortKey) {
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

<div class="table">
  <table>
    <thead>
      <tr>
        {#each COLUMNS as column (column.key)}
          <th class="sortable {column.cls ?? ''}" aria-sort={ariaSort(column.key)} onclick={() => sort(column.key)}>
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
      </tr>
    </thead>
    <tbody>
      {#each sorted as row (row.row_no)}
        <tr>
          <td class="col-rowno">{row.row_no}</td>
          <td>{row.student_no || "—"}</td>
          <td>{row.name || "—"}</td>
          <td class="col-problem">{problem(row)}</td>
          <td class="col-remedy">{remedy(row)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .col-rowno {
    width: 1%;
    color: var(--text-color-secondary);
    font-variant-numeric: tabular-nums;
  }

  .col-problem {
    color: var(--color-error);
  }

  /* 「问题」「怎么办」是唯一可能长的内容：左对齐并允许换行，不要用 ellipsis 吞掉原因 */
  .col-problem,
  .col-remedy {
    min-width: 12rem;
    white-space: normal;
    text-align: left;
  }

  .col-remedy {
    color: var(--text-color-secondary);
  }
</style>
