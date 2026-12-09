<script lang="ts">
  import {save} from "@tauri-apps/plugin-dialog";
  import {RecordCommand} from "$commands";
  import type {EntryRegistry} from "$routing/registry";
  import type {RecordOverlayName} from "$types";
  import {Result} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {clickOutside, findAnchor, POPUP_CENTERED, updatePosition} from "$actions";
  import {recordStore} from "$stores/recordStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import {appNavigate} from "$routing/app/navigate";
  import {CheckCircleIcon, CircleNotchIcon, WarningCircleIcon} from "phosphor-svelte";

  let {overlays}: {overlays: EntryRegistry<RecordOverlayName, AppEntryPayload>} = $props();

  let isVisible = $state(false);
  let isExporting = $state(false);
  let popoverStyle = $state("");
  let message = $state("");
  let result = $state<Result>(Result.None);
  /** 触发元素（查不到就居中）；同时兼作 clickOutside 的排除项 */
  let anchorEl = $state<HTMLElement | null>(null);
  /** 本次导出的条数 */
  let exportingCount = $state(0);

  /** 载荷快照：筛选集与选中集都由页面给 —— 筛选条件是页面视图，从 store 推不出来 */
  let filtered = $state<number[]>([]);
  let selected = $state<number[]>([]);

  /** 请求关闭：地址回退到父级（关闭是导航，不是本地状态）；`close()` 只留给注册表执行真正的隐藏 */
  function requestClose() {
    appNavigate.leave(AppEntry.exportRecord);
  }

  /** 载荷为空（深链只有地址）⇒ 不开，降级为纯导航。形状直接取声明，不在此重写一遍 */
  function open(payload: AppEntryPayload["export-record"] | undefined) {
    if (!payload || !Array.isArray(payload.filtered) || !Array.isArray(payload.selected)) return;
    filtered = payload.filtered;
    selected = payload.selected;
    message = "";
    result = Result.None;
    exportingCount = 0;
    anchorEl = findAnchor(AppEntry.exportRecord);
    popoverStyle = anchorEl ? updatePosition(anchorEl) : POPUP_CENTERED;
    isVisible = true;
  }

  function close() {
    isVisible = false;
  }

  async function doExport(ids: readonly number[]) {
    if (isExporting || ids.length == 0) return;
    // 弹出保存对话框：默认文件名可修改，格式 xlsx
    const path = await save({
      defaultPath: `历史记录-${Date.now()}.xlsx`,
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
      // 命令签名是 ts-rs 对 i64 的投影，运行期就是同一批 number —— **不能**构造真 BigInt，
      // 否则 IPC 的 JSON.stringify 会抛 "Do not know how to serialize a BigInt"
      await RecordCommand.expose(path, ids as unknown as bigint[]);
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
    if (recordStore.records.length == 0) {
      messageStore.show("没有可导出的记录，先完成一次点名再来导出");
      return;
    }
    void doExport(recordStore.records.map((record) => Number(record.id)));
  }

  function exportFiltered() {
    void doExport(filtered);
  }

  function exportSelected() {
    void doExport(selected);
  }

  $effect(() => {
    overlays.register(AppEntry.exportRecord, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.exportRecord);
  });
</script>

{#if isVisible}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="popover" style={popoverStyle} use:clickOutside={{callback: requestClose, exclude: anchorEl ?? undefined}}>
    <h3 class="text-title">导出记录</h3>
    <span class="text-content">选择导出范围</span>

    <div class="card" class:busy={isExporting} onclick={exportAll}>
      <span class="text-subtitle">导出全部</span>
      <span class="text-content">共 {recordStore.records.length} 条记录</span>
    </div>

    {#if filtered.length > 0 && recordStore.records.length != filtered.length}
      <div class="card" class:busy={isExporting} onclick={exportFiltered}>
        <span class="text-subtitle">导出筛选后的</span>
        <span class="text-content">共 {filtered.length} 条记录</span>
      </div>
    {/if}

    {#if selected.length > 0}
      <div class="card" class:busy={isExporting} onclick={exportSelected}>
        <span class="text-subtitle">导出选中</span>
        <span class="text-content">已选 {selected.length} 条记录</span>
      </div>
    {/if}

    {#if result == Result.Doing}
      <div class="status">
        <CircleNotchIcon class="spin" size="18" weight="bold" />
        <span class="text-content">正在导出 {exportingCount} 条记录</span>
      </div>
    {:else if result == Result.Success}
      <div class="status success">
        <CheckCircleIcon size="18" weight="bold" />
        <span class="text-content">已导出 {exportingCount} 条记录</span>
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
