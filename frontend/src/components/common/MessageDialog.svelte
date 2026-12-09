<script lang="ts">
  import {messageStore} from "$stores/messageStore.svelte";

  let prompt = $derived(messageStore.prompt);

  function dismiss() {
    if (prompt !== null) {
      messageStore.answer(false);
    } else {
      messageStore.close();
    }
  }

  function focusOnMount(node: HTMLButtonElement) {
    node.focus();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") dismiss();
  }
</script>

{#if messageStore.isOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={dismiss} onkeydown={onKeydown}>
    <div class="dialog" role="alertdialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()}>
      <p class="message-text">{prompt?.text ?? messageStore.text}</p>
      <div class="button-group">
        {#if prompt}
          <button class="button" onclick={() => messageStore.answer(false)} use:focusOnMount>{prompt.cancel}</button>
          <button class="button error" onclick={() => messageStore.answer(true)}>{prompt.confirm}</button>
        {:else}
          <button class="button yes" onclick={dismiss} use:focusOnMount>确定</button>
        {/if}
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
    color: var(--on-surface);
    user-select: text;
  }
</style>
