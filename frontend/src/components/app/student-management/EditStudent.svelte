<script lang="ts">
  import {classStore} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {studentStore} from "$stores/studentStore.svelte";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName, StudentSingleUpdate, StudentTable} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {StudentCommand} from "$commands";
  import {DateTimeUtils, IdUtils} from "$utils";
  import {appNavigate} from "$routing/app/navigate";
  import {CheckIcon, WarningCircleIcon} from "phosphor-svelte";

  let {
    overlays,
    onchanged,
  }: {
    overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>;
    /** 保存成功后回报实际改到的学生 id，页面据此提示「已移出当前视图 N 名」 */
    onchanged?: (ids: number[]) => void;
  } = $props();

  type TagState = "keep" | "add" | "remove";

  let isVisible = $state(false);
  let isSaving = $state(false);
  let seeded = $state(false);
  let targetIds = $state<number[]>([]);
  let editResult = $state<StudentSingleUpdate | undefined>(undefined);

  const targets = $derived(
    targetIds.map((id) => studentStore.get(id)).filter((row): row is StudentTable => row != null),
  );
  const single = $derived(targets.length === 1);

  /** 单选：文本与班级草稿；标签是目标集合，保存时与当前集合做差集 */
  let draftNo = $state("");
  let draftName = $state("");
  let draftClass = $state(0);
  let draftTags = $state<Set<number>>(new Set());
  const canSaveSingle = $derived(draftNo.trim() !== "" && draftName.trim() !== "" && !isSaving);

  /** 多选：班级默认「不修改」；标签三态循环是接口形状（不动 / 添加 / 移除）的直接投影 */
  let classChoice = $state("none");
  let tagStates = $state<Map<number, TagState>>(new Map());

  const singleClassOptions = $derived.by(() => {
    const options = classStore.active.map((row) => ({id: Number(row.id), name: classStore.displayName(row)}));
    if (!single) return options;
    const current = Number(targets[0].class_id);
    if (options.some((option) => option.id === current)) return options;
    const archived = classStore.get(current);
    if (archived) {
      options.unshift({id: current, name: `${classStore.displayName(archived)}（已归档）`});
    }
    return options;
  });

  /** 先由 targets 建草稿；数据还没到齐时等仓库加载完成，避免把「空标签集」当成用户的真实选择 */
  $effect(() => {
    if (seeded || targets.length === 0) return;
    if (!classStore.loadedOnce || !tagStore.loadedOnce || !studentTagStore.loadedOnce) return;

    if (targets.length === 1) {
      const row = targets[0];
      draftNo = row.student_no;
      draftName = row.name;
      draftClass = Number(row.class_id);
      draftTags = new Set(studentTagStore.idsOf(row.id));
    } else {
      classChoice = "none";
      tagStates = new Map(tagStore.tags.map((tag) => [Number(tag.id), "keep" as TagState]));
    }
    seeded = true;
  });

  function open(ids: number[] | undefined) {
    if (!ids || ids.length === 0) return;
    targetIds = ids;
    isVisible = true;
    seeded = false;
    editResult = undefined;
    isSaving = false;
    if (studentStore.students.length === 0) void studentStore.load();
    if (!classStore.loadedOnce) void classStore.load();
    if (!tagStore.loadedOnce) void tagStore.load();
    if (!studentTagStore.loadedOnce) void studentTagStore.load();
  }

  function close() {
    isVisible = false;
    targetIds = [];
    seeded = false;
    editResult = undefined;
    isSaving = false;
  }

  function requestClose() {
    appNavigate.leave(AppEntry.editStudent);
  }

  function toggleTag(id: number) {
    const next = new Set(draftTags);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    draftTags = next;
  }

  function tagState(id: number): TagState {
    return tagStates.get(id) ?? "keep";
  }

  function cycleTag(id: number) {
    const next = new Map(tagStates);
    const current = next.get(id) ?? "keep";
    next.set(id, current === "keep" ? "add" : current === "add" ? "remove" : "keep");
    tagStates = next;
  }

  async function saveSingle() {
    if (!single || !canSaveSingle) return;
    const row = targets[0];
    const student_no = draftNo.trim();
    const name = draftName.trim();
    isSaving = true;
    try {
      const result = await StudentCommand.update({
        id: row.id,
        student_no,
        name,
        class_id: IdUtils.fromNumber(draftClass),
      });
      if (result.type === "Conflict") {
        editResult = result;
        return;
      }
      studentStore.upsert(result.data);

      const before = new Set(studentTagStore.idsOf(row.id));
      const add = [...draftTags].filter((id) => !before.has(id));
      const remove = [...before].filter((id) => !draftTags.has(id));
      if (add.length > 0 || remove.length > 0) {
        await studentTagStore.apply([row.id], add, remove);
      }
      onchanged?.([Number(row.id)]);
      requestClose();
    } catch (e) {
      messageStore.show(e);
    } finally {
      isSaving = false;
    }
  }

  async function saveMulti() {
    if (targets.length === 0 || isSaving) return;
    const ids = targets.map((row) => row.id);
    const add: number[] = [];
    const remove: number[] = [];
    for (const [tagId, state] of tagStates) {
      if (state === "add") add.push(tagId);
      else if (state === "remove") remove.push(tagId);
    }

    isSaving = true;
    try {
      if (classChoice !== "none") {
        const rows = await StudentCommand.setClass(ids, IdUtils.fromNumber(classChoice));
        rows.forEach((row) => studentStore.upsert(row));
      }
      if (add.length > 0 || remove.length > 0) {
        await studentTagStore.apply(ids, add, remove);
      }
      onchanged?.(ids.map(Number));
      requestClose();
    } catch (e) {
      messageStore.show(e);
    } finally {
      isSaving = false;
    }
  }

  $effect(() => {
    overlays.register(AppEntry.editStudent, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.editStudent);
  });
</script>

{#if isVisible}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={(e) => e.target === e.currentTarget && requestClose()}>
    <form
      class="dialog edit-dialog"
      onsubmit={(e) => {
        e.preventDefault();
        if (single) void saveSingle();
        else void saveMulti();
      }}
    >
      <h3 class="title">{single ? "修改学生" : `批量修改 ${targets.length} 名学生`}</h3>

      {#if targets.length === 0}
        <p class="subtitle">未找到要修改的学生，可能已被删除。</p>
        <div class="button-group">
          <button class="button" onclick={requestClose} type="button">关闭</button>
        </div>
      {:else if !seeded}
        <p class="subtitle">正在加载班级与标签...</p>
      {:else}
        <div class="fields">
          {#if single}
            <div class="field form">
              <span class="label">学号</span>
              <input
                aria-describedby={editResult?.type === "Conflict" ? "student-no-error" : undefined}
                aria-invalid={editResult?.type === "Conflict"}
                bind:value={draftNo}
                oninput={() => {
                  if (editResult) editResult = undefined;
                }}
                type="text"
              />
              {#if editResult && editResult.type === "Conflict"}
                {@const createdAt = DateTimeUtils.format(editResult.data.created_at)}
                <p class="error" id="student-no-error">
                  <WarningCircleIcon size="14" weight="fill" />
                  <span>该学号已被 <b>{editResult.data.name}</b> 使用（创建于 {createdAt}）</span>
                </p>
              {/if}
            </div>
            <div class="field form">
              <span class="label">姓名</span>
              <input
                bind:value={draftName}
                oninput={() => {
                  if (editResult) editResult = undefined;
                }}
                type="text"
              />
            </div>
          {/if}

          <div class="field form">
            <span class="label">班级</span>
            {#if single}
              <select bind:value={draftClass}>
                {#each singleClassOptions as option (option.id)}
                  <option value={option.id}>{option.name}</option>
                {/each}
              </select>
            {:else}
              <select bind:value={classChoice}>
                <option value="none">不修改</option>
                {#each classStore.active as row (row.id)}
                  <option value={String(row.id)}>{classStore.displayName(row)}</option>
                {/each}
              </select>
            {/if}
          </div>

          <div class="field form">
            <span class="label">标签</span>
            <div class="tag-box">
              {#if tagStore.tags.length === 0}
                <span class="muted">还没有标签</span>
              {:else}
                {#each tagStore.tags as tag (tag.id)}
                  {@const id = Number(tag.id)}
                  {#if single}
                    {@const on = draftTags.has(id)}
                    <button aria-pressed={on} class="tag-option" class:on onclick={() => toggleTag(id)} type="button">
                      <span class="dot" style:background={tag.color}></span>
                      <span>{tag.name}</span>
                      {#if on}<CheckIcon size="12" weight="bold" />{/if}
                    </button>
                  {:else}
                    {@const state = tagState(id)}
                    <button
                      aria-pressed={state !== "keep"}
                      class="tag-option"
                      class:add={state === "add"}
                      class:remove={state === "remove"}
                      onclick={() => cycleTag(id)}
                      title={state === "keep" ? "当前：不动" : state === "add" ? "当前：添加" : "当前：移除"}
                      type="button"
                    >
                      {#if state === "add"}<span class="mark">+</span>{:else if state === "remove"}<span class="mark">
                          −
                        </span>{/if}
                      <span class="dot" style:background={tag.color}></span>
                      <span>{tag.name}</span>
                    </button>
                  {/if}
                {/each}
              {/if}
            </div>
            {#if !single}
              <p class="hint">点击标签切换：不动 / 添加 / 移除</p>
            {/if}
          </div>
        </div>
      {/if}

      <div class="button-group">
        <button class="button" disabled={isSaving} onclick={requestClose} type="button">取消</button>
        {#if targets.length > 0}
          <button class="button yes" disabled={single ? !canSaveSingle : isSaving || !seeded} type="submit">
            {isSaving ? "保存中..." : "保存"}
          </button>
        {/if}
      </div>
    </form>
  </div>
{/if}

<style>
  .edit-dialog {
    width: min(34rem, 80vw);
    max-height: 80%;
  }

  .tag-box {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-xxs);
    min-height: var(--control-h);
    padding: var(--space-xxs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-md);
  }

  .tag-option {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    padding: 3px var(--space-xs);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-round);
    background: transparent;
    color: var(--text-color-content);
    font-family: inherit;
    font-size: var(--font-size-xs);
    cursor: pointer;
  }

  .tag-option:hover {
    border-color: var(--color-primary);
  }

  .tag-option.on {
    border-color: var(--color-primary);
    background: var(--color-primary);
    color: var(--color-page);
  }

  .tag-option.add {
    border-color: var(--color-primary);
    background: color-mix(in srgb, var(--color-primary) 12%, transparent);
    color: var(--color-primary);
  }

  .tag-option.remove {
    border-color: var(--color-error);
    background: color-mix(in srgb, var(--color-error) 10%, transparent);
    color: var(--color-error);
  }

  .mark {
    font-weight: var(--font-weight-bold);
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: var(--radius-round);
  }

  .muted {
    color: var(--text-color-placeholder);
    font-size: var(--font-size-sm);
  }
</style>
