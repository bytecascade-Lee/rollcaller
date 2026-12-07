<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import {save} from "@tauri-apps/plugin-dialog";
  import {StudentCommand} from "$commands";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName} from "$types";
  import {Result} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {clickOutside, findAnchor, POPUP_CENTERED, updatePosition} from "$actions";
  import {appNavigate} from "$routing/app/navigate";
  import {CheckCircleIcon, CircleNotchIcon, WarningCircleIcon} from "phosphor-svelte";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  let isVisible = $state(false);
  let isExporting = $state(false);
  let popoverStyle = $state("");
  let message = $state("");
  let result = $state<Result>(Result.None);
  /** 触发元素，查不到就居中，同时兼作 clickOutside 的排除项 */
  let anchor = $state<HTMLElement | null>(null);
  /** 本次导出的条数与落盘文件名 —— 导出中/成功后要给人看的东西 */
  let exportingCount = $state(0);

  let filtered = $state<number[]>([]);
  let selected = $state<number[]>([]);

  // [TODO]：此处获取 payload 类型时应传递 AppEntry.exportStudent，而不是原始字符串
  function open(payload: AppEntryPayload["export-student"] | undefined) {
    if (!payload || !Array.isArray(payload.filtered) || !Array.isArray(payload.selected)) return;
    filtered = payload.filtered;
    selected = payload.selected;
    message = "";
    result = Result.None;
    exportingCount = 0;
    anchor = findAnchor(AppEntry.exportStudent);
    popoverStyle = anchor ? updatePosition(anchor) : POPUP_CENTERED;
    isVisible = true;
  }

  function close() {
    isVisible = false;
  }

  function requestClose() {
    appNavigate.leave(AppEntry.exportStudent);
  }

  async function doExport(ids: readonly number[]) {
    if (isExporting || ids.length == 0) return;
    // 弹出保存对话框：默认文件名可修改，格式 xlsx
    const path = await save({
      defaultPath: `学生名单-${Date.now()}.xlsx`,
      filters: [{name: "Excel", extensions: ["xlsx"]}],
    });
    if (!path) {
      console.debug("[export] 用户取消了保存位置选择");
      return;
    }
    exportingCount = ids.length;
    isExporting = true;
    result = Result.Doing;
    try {
      await StudentCommand.expose(path, ids as unknown as bigint[]);
      result = Result.Success;
      setTimeout(requestClose, 2500);
    } catch (e) {
      result = Result.Error;
      message = String(e);
    } finally {
      isExporting = false;
    }
  }

  function exportAll() {
    if (studentStore.students.length == 0) {
      messageStore.show("没有可导出的学生，请先在「学生管理」里添加学生");
      return;
    }
    void doExport(studentStore.students.map((student) => Number(student.id)));
  }

  function exportFiltered() {
    void doExport(filtered);
  }

  function exportSelected() {
    void doExport(selected);
  }

  $effect(() => {
    overlays.register(AppEntry.exportStudent, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.exportStudent);
  });
</script>

{#if isVisible}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="popover" style={popoverStyle} use:clickOutside={{callback: requestClose, exclude: anchor ?? undefined}}>
    <h3 class="text-title">导出学生</h3>
    <span class="text-content">选择导出范围</span>

    <div class="card" class:busy={isExporting} onclick={exportAll}>
      <span class="text-subtitle">导出全部</span>
      <span class="text-content">共 {studentStore.students.length} 名学生</span>
    </div>

    {#if selected.length > 0 && studentStore.students.length != selected.length}
      <div class="card" class:busy={isExporting} onclick={exportSelected}>
        <span class="text-subtitle">导出被选中的</span>
        <span class="text-content">共 {selected.length} 名学生</span>
      </div>
    {/if}

    {#if filtered.length > 0 && studentStore.students.length != filtered.length}
      <div class="card" class:busy={isExporting} onclick={exportFiltered}>
        <span class="text-subtitle">导出筛选后的</span>
        <span class="text-content">共 {filtered.length} 名学生</span>
      </div>
    {/if}

    {#if result == Result.Doing}
      <div class="status">
        <CircleNotchIcon class="spin" size="18" weight="bold" />
        <span class="text-content">正在导出 {exportingCount} 名学生</span>
      </div>
    {:else if result == Result.Success}
      <div class="status success">
        <CheckCircleIcon size="18" weight="bold" />
        <span class="text-content">已导出 {exportingCount} 名学生</span>
      </div>
    {:else if result == Result.Error}
      <div class="status error">
        <WarningCircleIcon size="18" weight="bold" />
        <span class="text-content">{message}</span>
      </div>
    {/if}

    <div class="button-group">
      <button type="button" class="button" onclick={requestClose} disabled={isExporting}> 取消 </button>
    </div>
  </div>
{/if}

<style>
  /* 导出中 / 成功 / 失败：图标 + 文本，统一走状态色（与导入预览的提示条同风格，不铺底色） */
  .status {
    display: flex;
    align-items: flex-start;
    gap: var(--space-xs);
    padding-top: var(--space-xxs);
    color: var(--text-color-content);
  }

  .status :global(svg) {
    flex-shrink: 0;
    margin-top: 1px;
  }

  .status.success {
    color: var(--color-success);
  }

  .status.error {
    color: var(--color-error);
  }

  /* 失败信息常带换行（anyhow 的链式原因）或长路径，保留原样并强制断行 */
  .status .text-content {
    overflow-wrap: anywhere;
    white-space: pre-wrap;
    user-select: text;
  }

  /* 导出期间范围卡片不可再点，避免重复导出 */
  .card.busy {
    opacity: 0.55;
    pointer-events: none;
  }
</style>
