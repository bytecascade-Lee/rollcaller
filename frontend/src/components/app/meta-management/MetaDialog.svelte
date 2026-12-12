<script lang="ts">
  import ColorPalette from "$components/common/ColorPalette.svelte";
  import {ClassCommand, TagCommand} from "$commands";
  import {classStore, DEFAULT_CLASS_ID} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import type {ClassTable, TagTable} from "$types";
  import {ColorUtils} from "$utils";

  let {
    kind,
    row = null,
    onclose,
  }: {
    kind: "class" | "tag";
    row?: ClassTable | TagTable | null;
    onclose: () => void;
  } = $props();

  const isEdit = $derived(row !== null);
  const label = $derived(kind === "class" ? "班级" : "标签");
  // 弹窗按 kind / row 条件挂载，props 在生命周期内不变；这里要的是初始值快照
  // svelte-ignore state_referenced_locally
  const isDefaultClass = $derived(kind === "class" && row !== null && Number(row.id) === Number(DEFAULT_CLASS_ID));

  // svelte-ignore state_referenced_locally
  let name = $state(row === null ? "" : isDefaultClass ? classStore.displayName(row as ClassTable) : row.name);
  // svelte-ignore state_referenced_locally
  let color = $state(
    row?.color ?? ColorUtils.paletteColor(kind === "class" ? classStore.classes.length : tagStore.tags.length),
  );
  let busy = $state(false);

  const canSubmit = $derived(name.trim() !== "" && !busy);

  function close() {
    if (!busy) onclose();
  }

  async function submit() {
    if (!canSubmit) return;
    busy = true;
    try {
      if (kind === "class") {
        if (row !== null) {
          const target = row as ClassTable;
          const nextName = isDefaultClass ? target.name : name.trim();
          const updated = await ClassCommand.update(Number(target.id), nextName, color);
          classStore.upsert(updated);
        } else {
          const created = await ClassCommand.create(name.trim(), color);
          classStore.upsert(created);
        }
      } else if (row !== null) {
        const updated = await TagCommand.update(Number(row.id), name.trim(), color);
        tagStore.upsert(updated);
      } else {
        const created = await TagCommand.create(name.trim(), color);
        tagStore.upsert(created);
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
    class="dialog meta-dialog"
    onsubmit={(e) => {
      e.preventDefault();
      void submit();
    }}
  >
    <h3 class="title">{isEdit ? "修改" : "新建"}{label}</h3>
    <p class="subtitle">
      {#if kind === "class"}
        班级用于区分名单；改色后学生表与点名范围会立即跟随。
      {:else}
        标签用于跨班聚合，只影响点名范围，不会筛选学生管理页。
      {/if}
    </p>

    <div class="fields">
      <div class="field form">
        <span class="label">名称</span>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          autofocus={!isEdit}
          bind:value={name}
          disabled={isDefaultClass}
          maxlength="32"
          placeholder={kind === "class" ? "如 高二(3)班" : "如 三好学生"}
          type="text"
        />
      </div>
      <div class="field form">
        <span class="label">颜色</span>
        <ColorPalette value={color} onchange={(next) => (color = next)} />
      </div>
    </div>

    <div class="button-group">
      <button class="button" disabled={busy} onclick={close} type="button">取消</button>
      <button class="button yes" disabled={!canSubmit} type="submit">
        {busy ? "保存中..." : isEdit ? "保存" : "创建"}
      </button>
    </div>
  </form>
</div>

<style>
  .meta-dialog {
    width: min(26rem, 85vw);
    max-height: 80%;
  }
</style>
