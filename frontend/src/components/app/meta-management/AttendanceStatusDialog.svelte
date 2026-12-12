<script lang="ts">
  import {AttendanceStatusCommand} from "$commands";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import type {AttendanceStatus} from "$types";

  let {status, onclose}: {status: AttendanceStatus; onclose: () => void} = $props();

  // 弹窗每次打开都由父组件按选中的状态重新挂载；草稿要的是那一行的初始值
  // svelte-ignore state_referenced_locally
  let name = $state(status.name);
  // svelte-ignore state_referenced_locally
  let background = $state(status.background);
  // svelte-ignore state_referenced_locally
  let color = $state(status.color);
  // svelte-ignore state_referenced_locally
  let remark = $state(status.remark ?? "");
  let busy = $state(false);

  const canSubmit = $derived(name.trim() !== "" && !busy);

  function close() {
    if (!busy) onclose();
  }

  async function submit() {
    if (!canSubmit) return;
    busy = true;
    try {
      await AttendanceStatusCommand.update({
        ...status,
        name: name.trim(),
        background,
        color,
        remark: remark.trim() === "" ? null : remark.trim(),
      });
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
    <h3 class="title">修改出勤状态</h3>
    <p class="subtitle">名称、配色与备注会立刻反映到点名页和历史记录页的徽标上。</p>

    <div class="fields">
      <div class="field form">
        <span class="label">名称</span>
        <input bind:value={name} maxlength="16" type="text" />
      </div>
      <div class="field form">
        <span class="label">底色</span>
        <span class="color-row">
          <input aria-label="徽标底色" bind:value={background} class="color-picker" type="color" />
          <span class="swatch" style:background></span>
          <span class="color-value">{background}</span>
        </span>
      </div>
      <div class="field form">
        <span class="label">文字色</span>
        <span class="color-row">
          <input aria-label="徽标文字色" bind:value={color} class="color-picker" type="color" />
          <span class="swatch" style:background={color}></span>
          <span class="color-value">{color}</span>
        </span>
      </div>
      <div class="field form">
        <span class="label">备注</span>
        <textarea bind:value={remark} maxlength="120" placeholder="这条状态的补充说明，可留空" rows="2"></textarea>
      </div>
    </div>

    <div class="preview-row">
      <span class="preview-label">预览</span>
      <span class="preview" style:background style:color>{name.trim() || "（未命名）"}</span>
    </div>

    <div class="button-group">
      <button class="button" disabled={busy} onclick={close} type="button">取消</button>
      <button class="button yes" disabled={!canSubmit} type="submit">{busy ? "保存中..." : "保存"}</button>
    </div>
  </form>
</div>

<style>
  .color-row {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  .color-picker {
    width: 44px;
    height: 30px;
    padding: 2px;
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-md);
    background: var(--color-page);
    cursor: pointer;
  }

  .swatch {
    width: 24px;
    height: 24px;
    border-radius: var(--radius-md);
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.14);
  }

  .color-value {
    color: var(--text-color-secondary);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
  }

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
