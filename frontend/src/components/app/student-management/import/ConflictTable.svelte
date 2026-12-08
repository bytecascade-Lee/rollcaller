<script lang="ts">
  import type {PlanRow} from "$types";
  import {ArrowDownIcon, ArrowsDownUpIcon, ArrowUpIcon, CheckIcon} from "phosphor-svelte";

  let {
    rows,
    disabled,
    onOverwrite,
  }: {
    rows: PlanRow[];
    disabled: boolean;
    onOverwrite: (studentNo: string, overwrite: boolean) => void;
  } = $props();

  type SortKey = "row_no" | "student_no" | "old_name" | "new_name";

  const COLUMNS: {key: SortKey; label: string; cls?: string}[] = [
    {key: "row_no", label: "Excel 行号", cls: "col-rowno"},
    {key: "student_no", label: "学号"},
    {key: "old_name", label: "原姓名"},
    {key: "new_name", label: "新姓名"},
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

  /** 已经决定过的行也留在这张表里，选中的那个按钮打勾，方便反悔 */
  function choice(row: PlanRow): boolean | null {
    if (row.action === "Overwrite") return true;
    if (row.action === "Retain") return false;
    return null;
  }

  function compareRows(a: PlanRow, b: PlanRow): number {
    switch (sortKey) {
      case "row_no":
        return a.row_no - b.row_no;
      case "student_no":
        return a.student_no.localeCompare(b.student_no, "zh-CN", {numeric: true});
      case "old_name":
        return (a.existing?.name ?? "").localeCompare(b.existing?.name ?? "", "zh-CN");
      case "new_name":
        return a.name.localeCompare(b.name, "zh-CN");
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
        <th class="col-ops">操作</th>
      </tr>
    </thead>
    <tbody>
      {#each sorted as row (row.row_no)}
        {@const picked = choice(row)}
        <tr>
          <td class="col-rowno">{row.row_no}</td>
          <td>{row.student_no}</td>
          <td class="col-old">{row.existing?.name ?? "—"}</td>
          <td class="col-new">{row.name || "—"}</td>
          <td class="col-ops">
            <div class="ops">
              <button
                type="button"
                class="button error"
                class:picked={picked === true}
                aria-pressed={picked === true}
                {disabled}
                onclick={() => onOverwrite(row.student_no, true)}
              >
                {#if picked === true}<CheckIcon size={14} />{/if}
                覆盖并恢复
              </button>
              <button
                type="button"
                class="button yes"
                class:picked={picked === false}
                aria-pressed={picked === false}
                {disabled}
                onclick={() => onOverwrite(row.student_no, false)}
              >
                {#if picked === false}<CheckIcon size={14} />{/if}
                保留原记录
              </button>
            </div>
          </td>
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

  /* 原姓名是即将被替换掉的那个，弱化并划掉；新姓名是结果，加重 */
  .col-old {
    color: var(--text-color-secondary);
    text-decoration: line-through;
    text-decoration-color: color-mix(in srgb, var(--color-error) 55%, transparent);
  }

  .col-new {
    font-weight: var(--font-weight-bold);
    color: var(--text-color-primary);
  }

  .col-ops {
    width: 1%;
  }

  .ops {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  .ops .button {
    gap: var(--space-xxs);
  }

  /* 已决定的那一个：内圈白边，和另一个实心按钮区分开，颜色仍按红/蓝 */
  .button.picked {
    box-shadow: inset 0 0 0 var(--border-size-xs) color-mix(in srgb, var(--color-page) 60%, transparent);
  }
</style>
