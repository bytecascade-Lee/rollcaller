<script lang="ts">
  import {clickOutside} from "$actions";
  import {updatePosition} from "$actions/updatePopupPosition";
  import Switch from "$components/common/Switch.svelte";
  import TriSwitch from "$components/common/TriSwitch.svelte";
  import {rollcallEngine} from "$services/RollcallEngine.svelte";
  import {rosterStore} from "$stores/rosterStore.svelte";
  import {ttsStore} from "$stores/TtsStore.svelte";
  import {TtsModeUtils} from "$utils";
  import {GearSixIcon} from "phosphor-svelte";

  let open = $state(false);
  let trigger = $state<HTMLButtonElement | null>(null);
  let popoverStyle = $state("");
  let resetting = $state(false);

  const ttsLabel = $derived(
    ttsStore.mode === "Off" ? "无播报" : ttsStore.mode === "SystemNative" ? "本地语音" : "云端语音",
  );
  const summary = $derived(`${rollcallEngine.allowRepetition ? "允许重复" : "禁止重复"} · ${ttsLabel}`);
  const calledCount = $derived(rosterStore.total - rosterStore.remaining);

  function refreshPosition() {
    if (!trigger) return;
    popoverStyle = updatePosition(trigger);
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
      <div class="settings-head">
        <span class="text-title">点名设置</span>
      </div>

      <button
        class="setting-row"
        type="button"
        onclick={() => (rollcallEngine.allowRepetition = !rollcallEngine.allowRepetition)}
      >
        <span class="setting-text">
          <span class="setting-label">允许重复点名</span>
          <span class="setting-hint">关闭后同一学生在本次启动内只点一次</span>
        </span>
        <Switch yes={rollcallEngine.allowRepetition} />
      </button>

      <button class="setting-row" type="button" disabled={rollcallEngine.isRolling} onclick={() => ttsStore.nextMode()}>
        <span class="setting-text">
          <span class="setting-label">语音播报</span>
          <span class="setting-hint">{ttsLabel}</span>
        </span>
        <TriSwitch value={TtsModeUtils.toId(ttsStore.mode)} />
      </button>

      <div class="settings-divider"></div>

      <div class="reset-row">
        <span class="setting-text">
          <span class="setting-label">已点名单</span>
          <span class="setting-hint">
            本次启动已点 {calledCount} / {rosterStore.total}，剩余 {rosterStore.remaining}
          </span>
        </span>
        <button
          class="button"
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

  .settings-button .summary {
    white-space: nowrap;
  }

  .settings-popover {
    width: 20rem;
    max-width: min(85vw, 20rem);
  }

  .settings-head {
    display: flex;
    align-items: center;
    padding: 0 var(--space-xs) var(--space-xxs);
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    width: 100%;
    padding: var(--space-xs);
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

  .setting-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .setting-label {
    color: var(--text-color-content);
  }

  .setting-hint {
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
  }

  .settings-divider {
    height: var(--border-size-xxs);
    margin: var(--space-xxs) var(--space-xs);
    background: var(--border-color-3);
  }

  .reset-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-sm);
    padding: var(--space-xs);
  }

  .reset-row .button {
    flex: none;
  }
</style>
