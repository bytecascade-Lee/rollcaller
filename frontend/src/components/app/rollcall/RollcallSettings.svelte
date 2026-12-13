<script lang="ts">
  import {rollcallEngine} from "$services/RollcallEngine.svelte";
  import {ttsStore} from "$stores/TtsStore.svelte";
  import {CloudIcon, GoogleChromeLogoIcon, InfinityIcon, XIcon} from "phosphor-svelte";

  // [TODO] 手动重置已点名单：暂不提供 UI 入口，当前只保留「全部点完自动开新一轮」。

  const repetitionTitle = $derived(rollcallEngine.allowRepetition ? "允许重复，点击关闭" : "禁止重复，点击开启");
  const ttsTitle = $derived(
    ttsStore.mode === "Off"
      ? "语音播报：暂无播报，点击切换"
      : ttsStore.mode === "SystemNative"
        ? "语音播报：本地播报，点击切换"
        : "语音播报：云端AI，点击切换",
  );
</script>

<div class="settings-icons">
  <button
    aria-label={repetitionTitle}
    aria-pressed={rollcallEngine.allowRepetition}
    class="icon-button"
    disabled={rollcallEngine.isRolling}
    onclick={() => (rollcallEngine.allowRepetition = !rollcallEngine.allowRepetition)}
    title={repetitionTitle}
    type="button"
  >
    {#if rollcallEngine.allowRepetition}
      <InfinityIcon size="18"/>
    {:else}
      <XIcon size="18"/>
    {/if}
  </button>

  <button
    aria-label={ttsTitle}
    class="icon-button"
    disabled={rollcallEngine.isRolling}
    onclick={() => ttsStore.nextMode()}
    title={ttsTitle}
    type="button"
  >
    {#if ttsStore.mode === "Off"}
      <XIcon size="18"/>
    {:else if ttsStore.mode === "SystemNative"}
      <GoogleChromeLogoIcon size="18"/>
    {:else}
      <CloudIcon size="18"/>
    {/if}
  </button>
</div>

<style>
  .settings-icons {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }
</style>
