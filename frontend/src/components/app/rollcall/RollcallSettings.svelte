<script lang="ts">
  import {clickOutside} from "$actions";
  import Switch from "$components/common/Switch.svelte";
  import TriSwitch from "$components/common/TriSwitch.svelte";
  import {rollcallEngine} from "$services/RollcallEngine.svelte";
  import {rosterStore} from "$stores/rosterStore.svelte";
  import {ttsStore} from "$stores/TtsStore.svelte";
  import {TtsModeUtils} from "$utils";
  import {GearSixIcon} from "phosphor-svelte";

  /** 浮层宽度：与 CSS 的 `width` 保持一致 */
  const MENU_WIDTH = 208;

  let open = $state(false);
  let trigger = $state<HTMLButtonElement | null>(null);
  let popoverStyle = $state("");
  let resetting = $state(false);

  const ttsLabel = $derived(
    ttsStore.mode === "Off" ? "暂停播报" : ttsStore.mode === "SystemNative" ? "本地语音" : "云端语音",
  );
  const summary = $derived(`${rollcallEngine.allowRepetition ? "允许重复" : "禁止重复"} · ${ttsLabel}`);
  const calledCount = $derived(rosterStore.total - rosterStore.remaining);

  function refreshPosition() {
    if (!trigger) return;
    const rect = trigger.getBoundingClientRect();
    // 居中挂在按钮下方；左右都夹在视口内，避免右侧溢出
    const centered = rect.left + rect.width / 2 - MENU_WIDTH / 2;
    const left = Math.round(Math.max(8, Math.min(centered, window.innerWidth - MENU_WIDTH - 8)));
    popoverStyle = `position: fixed; top: ${Math.round(rect.bottom + 6)}px; left: ${left}px`;
  }

  function close() {
    open = false;
  }

  function toggle() {
    if (open) {
      close();
      return;
    }
    refreshPosition();
    open = true;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && open) close();
  }

  async function resetCalled() {
    resetting = true;
    try {
      await rollcallEngine.resetCalled();
    } finally {
      resetting = false;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onresize={() => open && refreshPosition()} />

<div class="entry">
  <button
    aria-expanded={open}
    aria-haspopup="dialog"
    bind:this={trigger}
    class="settings-button"
    onclick={toggle}
    title={summary}
    type="button"
  >
    <GearSixIcon size="16" />
    <span class="summary">{summary}</span>
  </button>

  {#if open}
    <div
      class="popover settings-popover"
      style={popoverStyle}
      use:clickOutside={{callback: close, exclude: trigger ?? undefined}}
    >
      <span class="settings-title">点名设置</span>

      <button
        class="setting-row"
        type="button"
        onclick={() => (rollcallEngine.allowRepetition = !rollcallEngine.allowRepetition)}
      >
        <span class="setting-label">允许重复</span>
        <Switch yes={rollcallEngine.allowRepetition} />
      </button>

      <button class="setting-row" type="button" disabled={rollcallEngine.isRolling} onclick={() => ttsStore.nextMode()}>
        <span class="setting-label">{ttsLabel}</span>
        <TriSwitch value={TtsModeUtils.toId(ttsStore.mode)} />
      </button>

      <div class="settings-divider"></div>

      <div class="reset-row">
        <span class="reset-meta">已点 {calledCount}/{rosterStore.total}</span>
        <button
          class="button reset-button"
          type="button"
          disabled={rollcallEngine.isRolling || resetting || calledCount === 0}
          onclick={() => void resetCalled()}
        >
          重置
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .entry {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .settings-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 28px;
    padding: 0 var(--space-xs);
    border: none;
    border-radius: var(--radius-sm);
    background: var(--color-page);
    color: var(--text-color-content);
    font-family: inherit;
    font-size: var(--font-size-xs);
    cursor: pointer;
    transition: background-color var(--transition-duration-md) var(--transition-ease);
    user-select: none;
  }

  .settings-button:hover {
    background: var(--color-hover);
    color: var(--color-primary);
  }

  .settings-button:active {
    background: var(--color-active);
  }

  .summary {
    white-space: nowrap;
  }

  .settings-popover {
    width: 208px;
    min-width: 0;
    max-width: calc(100vw - 16px);
    gap: 2px;
    padding: var(--space-xs);
  }

  .settings-title {
    padding: 0 var(--space-xxs) var(--space-xxs);
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
  }

  .setting-row {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    width: 100%;
    padding: var(--space-xxs);
    border: none;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text-color-content);
    font-family: inherit;
    font-size: var(--font-size-sm);
    text-align: left;
    cursor: pointer;
  }

  .setting-row:hover:not(:disabled) {
    background: var(--color-hover);
  }

  .setting-row:disabled {
    cursor: not-allowed;
    opacity: 0.6;
  }

  .setting-label {
    flex: 1;
    min-width: 0;
  }

  .settings-divider {
    height: var(--border-size-xxs);
    margin: var(--space-xxs) var(--space-xxs);
    background: var(--border-color-3);
  }

  .reset-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-xs);
    padding: var(--space-xxs);
  }

  .reset-meta {
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    white-space: nowrap;
  }

  .reset-button {
    flex: none;
    padding: 2px 8px;
    font-size: var(--font-size-xs);
  }
</style>
