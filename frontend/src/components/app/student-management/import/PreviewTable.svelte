<script lang="ts">
  import type {SheetPreview} from "$types";
  import {ArrowFatRightIcon} from "phosphor-svelte";

  let {
    previewData,
    studentNoColumnIndex,
    nameColumnIndex,
    classColumnIndex,
    headerRows,
    disabled,
    onRoleChange,
    onHeaderRowsChange,
  }: {
    previewData: SheetPreview;
    studentNoColumnIndex: number;
    nameColumnIndex: number;
    classColumnIndex: number;
    headerRows: number;
    disabled: boolean;
    onRoleChange: (colIndex: number, role: string) => void;
    onHeaderRowsChange: (rows: number) => void;
  } = $props();

  // 表头行数指针（拖拽左侧隐形列的箭头设置忽略行数）
  let wrapEl = $state<HTMLDivElement | undefined>(undefined);
  let dragging = $state(false);

  /** 由指针 Y 坐标计算应忽略的行数：指向表头=0，指向数据行 i=忽略 0..i。位置统一相对内容顶部，兼容容器滚动 */
  function computeHeaderFromY(clientY: number): number {
    if (!wrapEl) return 0;
    const rows = Array.from(wrapEl.querySelectorAll("tbody tr")) as HTMLElement[];
    if (rows.length === 0) return 0;
    const wrapRect = wrapEl.getBoundingClientRect();
    const y = clientY - wrapRect.top + wrapEl.scrollTop;
    // 表头（列映射辅助行）区域：指向这里表示不忽略任何行
    const theadBottom = rows[0].getBoundingClientRect().top - wrapRect.top + wrapEl.scrollTop;
    if (y <= theadBottom) return 0;
    for (let i = 0; i < rows.length; i++) {
      const rect = rows[i].getBoundingClientRect();
      const top = rect.top - wrapRect.top + wrapEl.scrollTop;
      const bottom = rect.bottom - wrapRect.top + wrapEl.scrollTop;
      if (y >= top && y <= bottom) return i + 1;
    }
    return rows.length;
  }

  function moveArrow(clientY: number) {
    const next = computeHeaderFromY(clientY);
    if (next !== headerRows) onHeaderRowsChange(next);
  }

  function onArrowDown(e: PointerEvent) {
    if (disabled) return;
    e.preventDefault();
    dragging = true;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    moveArrow(e.clientY);
  }

  function onArrowMove(e: PointerEvent) {
    if (!dragging) return;
    moveArrow(e.clientY);
  }

  function onArrowUp() {
    dragging = false;
  }
</script>

<div class="table-area">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <!-- svelte-ignore a11y_interactive_supports_focus -->
  <div class="preview-table-wrap" bind:this={wrapEl}>
    <table class="preview-table">
      <thead>
        <tr>
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <!-- svelte-ignore a11y_interactive_supports_focus -->
          <th
            class="col-arrow"
            role="slider"
            aria-label="拖动设置要忽略的表头行数"
            aria-valuemin={0}
            aria-valuemax={previewData.rows.length}
            aria-valuenow={headerRows}
            onpointerdown={onArrowDown}
            onpointermove={onArrowMove}
            onpointerup={onArrowUp}
            onpointercancel={onArrowUp}
          >
            {#if headerRows === 0}
              <ArrowFatRightIcon size={20} weight="fill" style="color: var(--color-primary)" />
            {/if}
          </th>
          <th class="col-rowno">#</th>
          {#each Array(previewData.total_columns) as _, colIndex (colIndex)}
            <th
              class:is-no-col={studentNoColumnIndex == colIndex}
              class:is-name-col={nameColumnIndex == colIndex}
              class:is-class-col={classColumnIndex == colIndex}
            >
              <div class="col-head">
                <select
                  class="col-select"
                  class:sel-no={studentNoColumnIndex == colIndex}
                  class:sel-name={nameColumnIndex == colIndex}
                  class:sel-class={classColumnIndex == colIndex}
                  value={studentNoColumnIndex == colIndex
                    ? "student_no"
                    : nameColumnIndex == colIndex
                      ? "name"
                      : classColumnIndex == colIndex
                        ? "class"
                        : ""}
                  onchange={(e) => onRoleChange(colIndex, e.currentTarget.value)}
                  aria-label={`第 ${colIndex + 1} 列的映射`}
                >
                  <option value="">忽略此列</option>
                  <option value="student_no">学号</option>
                  <option value="name">姓名</option>
                  <option value="class">班级</option>
                </select>
              </div>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each previewData.rows as row, rowIndex (rowIndex)}
          <tr class:is-header={rowIndex < headerRows}>
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <!-- svelte-ignore a11y_interactive_supports_focus -->
            <td
              class="col-arrow"
              role="slider"
              aria-label="拖动设置要忽略的表头行数"
              aria-valuemin={0}
              aria-valuemax={previewData.rows.length}
              aria-valuenow={headerRows}
              onpointerdown={onArrowDown}
              onpointermove={onArrowMove}
              onpointerup={onArrowUp}
              onpointercancel={onArrowUp}
            >
              {#if rowIndex === headerRows - 1}
                <ArrowFatRightIcon size={20} weight="fill" style="color: var(--color-primary)" />
              {/if}
            </td>
            <td class="col-rowno">{rowIndex + 1}</td>
            {#each row as cell, colIndex (colIndex)}
              <td
                class:is-no-col={studentNoColumnIndex == colIndex}
                class:is-name-col={nameColumnIndex == colIndex}
                class:is-class-col={classColumnIndex == colIndex}
              >
                {cell || ""}
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="preview-summary">
    <span>
      共 {previewData.total_rows} 行 × {previewData.total_columns} 列 · 预览前 {previewData.rows.length} 行
    </span>
  </div>
</div>

<style>
  .table-area {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  /* 高度由外层决定（`flex: 1`），这里只是这一步唯一的滚动者 */
  .preview-table-wrap {
    flex: 1;
    min-height: 0;
    overflow: auto;
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    background: var(--color-page);
  }

  /* 表头行数指针所在列：冻结在左侧、背景不透明，滚动时仍可操控箭头 */
  .preview-table th.col-arrow,
  .preview-table td.col-arrow {
    position: sticky;
    left: 0;
    width: 2rem;
    min-width: 1.5rem;
    padding: 0;
    border: none;
    background: var(--color-page);
    text-align: center;
    vertical-align: middle;
    cursor: pointer;
    touch-action: none;
    z-index: var(--layer-2);
  }

  .preview-table thead th.col-arrow {
    background: color-mix(in srgb, var(--gray-12) 5%, var(--color-page));
    z-index: var(--layer-3);
  }

  .preview-table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    font-size: var(--font-size-xs);
  }

  .preview-table th,
  .preview-table td {
    padding: var(--space-xs) var(--space-sm);
    border-right: var(--border-size-xxs) solid var(--border-color-3);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
    white-space: nowrap;
    text-align: left;
  }

  .preview-table th:last-child,
  .preview-table td:last-child {
    border-right: none;
  }

  .preview-table tbody tr:last-child td {
    border-bottom: none;
  }

  .preview-table thead th {
    position: sticky;
    top: 0;
    z-index: var(--layer-2);
    background: color-mix(in srgb, var(--gray-12) 5%, var(--color-page));
    color: var(--text-color-primary);
    font-weight: var(--font-weight-medium);
  }

  .preview-table th.col-rowno,
  .preview-table td.col-rowno {
    position: sticky;
    left: 1.5rem; /* 让出左侧表头行数指针列 */
    width: var(--size-lg);
    min-width: var(--size-lg);
    border-left: var(--border-size-xxs) solid var(--border-color-3); /* 与指针列分隔 */
    text-align: center;
    color: var(--text-color-secondary);
    background: var(--color-page);
    z-index: var(--layer-1);
  }

  .preview-table thead th.col-rowno {
    z-index: var(--layer-3);
    background: color-mix(in srgb, var(--gray-12) 5%, var(--color-page));
  }

  .preview-table tbody tr.is-header td {
    background: color-mix(in srgb, var(--gray-12) 5%, var(--color-page));
    color: var(--text-color-secondary);
  }

  .preview-table tbody td.is-no-col {
    background: color-mix(in srgb, var(--color-primary) 8%, var(--color-page));
  }

  .preview-table tbody td.is-name-col {
    background: color-mix(in srgb, var(--green-6) 10%, var(--color-page));
  }

  .preview-table thead th.is-no-col {
    background: color-mix(in srgb, var(--color-primary) 8%, color-mix(in srgb, var(--gray-12) 5%, var(--color-page)));
  }

  .preview-table thead th.is-name-col {
    background: color-mix(in srgb, var(--green-6) 10%, color-mix(in srgb, var(--gray-12) 5%, var(--color-page)));
  }

  .preview-table tbody td.is-class-col {
    background: color-mix(in srgb, var(--color-warn) 10%, var(--color-page));
  }

  .preview-table thead th.is-class-col {
    background: color-mix(in srgb, var(--color-warn) 10%, color-mix(in srgb, var(--gray-12) 5%, var(--color-page)));
  }

  /* 表头：列号 + 内容预览 + 单一角色下拉 */
  .col-head {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-xxs);
    min-width: var(--size-xl);
  }

  .col-select {
    width: 100%;
    padding: var(--space-xxs) var(--space-xs);
    font-size: var(--font-size-xs);
    cursor: pointer;
    transition:
      border-color var(--transition-duration-fast) var(--transition-ease),
      background-color var(--transition-duration-fast) var(--transition-ease),
      color var(--transition-duration-fast) var(--transition-ease);
  }

  .col-select.sel-no {
    border-color: var(--color-primary);
    background: color-mix(in srgb, var(--color-primary) 10%, var(--color-page));
    color: var(--color-primary);
    font-weight: var(--font-weight-medium);
  }

  .col-select.sel-name {
    border-color: var(--green-6);
    background: color-mix(in srgb, var(--green-6) 12%, var(--color-page));
    color: var(--green-6);
    font-weight: var(--font-weight-medium);
  }

  .col-select.sel-class {
    border-color: var(--color-warn);
    background: color-mix(in srgb, var(--color-warn) 12%, var(--color-page));
    color: var(--color-warn-active);
    font-weight: var(--font-weight-medium);
  }

  .preview-summary {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-sm);
    flex-wrap: wrap;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }
</style>
