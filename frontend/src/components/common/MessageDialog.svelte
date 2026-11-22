<script lang="ts">
  import {messageStore} from "$stores/messageStore.svelte";

  function close() {
    messageStore.close();
  }

  /** 弹出来就把焦点放到「确定」上：回车即关，与 alert 的手感对齐 */
  function focusOnMount(node: HTMLButtonElement) {
    node.focus();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") close();
  }
</script>

{#if messageStore.text !== null}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={close} onkeydown={onKeydown}>
    <div class="popup message-popup" onclick={(e) => e.stopPropagation()}>
      <p class="message-text">{messageStore.text}</p>
      <div class="button-group">
        <button class="button yes" onclick={close} use:focusOnMount>确定</button>
      </div>
    </div>
  </div>
{/if}

<style>
  /* 错误文本常常带换行（anyhow 的链式原因）或很长的路径，保留原样并强制断行 */
  .message-text {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: var(--font-size-sm);
    color: var(--text-color-content);
    user-select: text;
  }

  .message-popup {
    /* 比 .popup 默认的 85% 更窄：一句话的提示不需要横贯整个窗口 */
    max-width: min(85vw, 32rem);
  }
</style>
