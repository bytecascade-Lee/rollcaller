<script lang="ts">
  import ColorPalette from "$components/common/ColorPalette.svelte";
  import {AttendanceStatusCommand} from "$commands";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import type {AttendanceStatus} from "$types";
  import {ColorUtils} from "$utils";

  let {status, onclose}: {status: AttendanceStatus | null; onclose: () => void} = $props();

  const isEdit = $derived(status !== null);
  // 弹窗每次打开都由父组件按选中状态重新挂载；草稿要的是那一行的初始值
  // svelte-ignore state_referenced_locally
  let name = $state(status?.name ?? "");
  // svelte-ignore state_referenced_locally
  let color = $state(status?.color ?? ColorUtils.paletteColor(attendanceStatusStore.all.length));
  let busy = $state(false);

  const canSubmit = $derived(name.trim() !== "" && !busy);
  const textColor = $derived(ColorUtils.readableTextColor(color));

  function close() {
    if (!busy) onclose();
  }

  async function submit() {
    if (!canSubmit) return;
    busy = true;
    try {
      if (status === null) {
        await AttendanceStatusCommand.create(name.trim(), color);
      } else {
        await AttendanceStatusCommand.update(Number(status.id), name.trim(), color);
      }
      // 徽标在点名页 / 历史页都是响应式读取本仓库，重载即全部跟着变
      await attendanceStatusStore.load();
      onclose();
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="overlay" onclick={(e) => e.target === e.currentTarget && close()}>
  <form
    class="dialog"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <h3 class="title">{isEdit ? "修改出勤状态" : "新建出勤状态"}</h3>
    <p class="subtitle">名称与颜色会立刻反映到点名页和历史记录页的徽标上。</p>

    <div class="fields">
      <div class="field form">
        <span class="label">名称</span>
        <input bind:value={name} maxlength="16" placeholder="例如：病假" type="text" />
      </div>
      <div class="field form">
        <span class="label">颜色</span>
        <ColorPalette value={color} onchange={(next) => (color = next)} />
      </div>
    </div>

    <div class="preview-row">
      <span class="preview-label">预览</span>
      <span class="preview" style:background={color} style:color={textColor}>{name.trim() || "（未命名）"}</span>
    </div>

    <div class="button-group">
      <button class="button" disabled={busy} onclick={close} type="button">取消</button>
      <button class="button yes" disabled={!canSubmit} type="submit">
        {busy ? "保存中..." : isEdit ? "保存" : "新建"}
      </button>
    </div>
  </form>
</div>

<style>
  .preview-row {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-xs) var(--space-sm);
    border-radius: var(--radius-md);
    background: var(--color-hover);
  }

  .preview-label {
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
  }

  .preview {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    min-width: 4rem;
    padding: 3px var(--space-sm);
    border-radius: var(--radius-md);
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
  }
</style>
