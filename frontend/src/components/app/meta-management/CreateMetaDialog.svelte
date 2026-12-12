<script lang="ts">
  import {ClassCommand, TagCommand} from "$commands";
  import {classStore} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import {ColorUtils} from "$utils";

  let {kind, onclose}: {kind: "class" | "tag"; onclose: () => void} = $props();

  let name = $state("");
  // 弹窗按 kind 条件挂载，kind 在生命周期内不变；这里要的是初始值快照，不是持续同步
  // svelte-ignore state_referenced_locally
  let color = $state(ColorUtils.paletteColor(kind === "class" ? classStore.classes.length : tagStore.tags.length));
  let busy = $state(false);

  const label = $derived(kind === "class" ? "班级" : "标签");
  const canSubmit = $derived(name.trim() !== "" && !busy);

  function close() {
    if (!busy) onclose();
  }

  async function submit() {
    const trimmed = name.trim();
    if (trimmed === "" || busy) return;
    busy = true;
    try {
      if (kind === "class") {
        const row = await ClassCommand.create(trimmed, color);
        classStore.upsert(row);
      } else {
        const row = await TagCommand.create(trimmed, color);
        tagStore.upsert(row);
      }
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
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
    <h3 class="title">新建{label}</h3>
    <p class="subtitle">
      {#if kind === "class"}
        班级用于区分名单；新建后可在左下角的筛选范围里选中它。
      {:else}
        标签用于跨班聚合，只影响点名范围，不会筛选学生管理页。
      {/if}
    </p>

    <div class="fields">
      <div class="field form">
        <span class="label">名称</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          autofocus
          bind:value={name}
          maxlength="32"
          placeholder={kind === "class" ? "如 高二(3)班" : "如 三好学生"}
          type="text"
        />
      </div>
      <div class="field form">
        <span class="label">颜色</span>
        <span class="color-row">
          <input aria-label="{label}颜色" bind:value={color} class="color-picker" type="color" />
          <span class="color-preview" style:background={color}></span>
          <span class="color-value">{color}</span>
        </span>
      </div>
    </div>

    <div class="button-group">
      <button class="button" disabled={busy} onclick={close} type="button">取消</button>
      <button class="button yes" disabled={!canSubmit} type="submit">{busy ? "创建中..." : "创建"}</button>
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

  .color-preview {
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
</style>
