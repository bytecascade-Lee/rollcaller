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
  import ClassPicker from "$components/common/ClassPicker.svelte";
  import TagPicker from "$components/common/TagPicker.svelte";
  import {WarningCircleIcon} from "phosphor-svelte";

  let {
    overlays,
    onchanged,
  }: {
    overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>;
    /** 保存成功后回报实际改到的学生 id，页面据此提示「已移出当前视图 N 名」 */
    onchanged?: (ids: number[]) => void;
  } = $props();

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
  let draftClass = $state<number | null>(null);
  let draftTags = $state<Set<number>>(new Set());
  const canSaveSingle = $derived(draftNo.trim() !== "" && draftName.trim() !== "" && draftClass !== null && !isSaving);

  /** 多选：复刻出勤状态的“字段前复选框，勾选才修改” */
  let updateClass = $state(false);
  let updateTags = $state(false);
  const canSaveMulti = $derived(!isSaving && (updateClass || updateTags) && (!updateClass || draftClass !== null));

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
      updateClass = false;
      updateTags = false;
      draftClass = null;
      draftTags = new Set();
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

  async function saveSingle() {
    if (!single || !canSaveSingle || draftClass === null) return;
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
    if (targets.length === 0 || !canSaveMulti) return;
    const ids = targets.map((row) => row.id);

    isSaving = true;
    try {
      if (updateClass && draftClass !== null) {
        const rows = await StudentCommand.setClass(ids, IdUtils.fromNumber(draftClass));
        rows.forEach((row) => studentStore.upsert(row));
      }
      if (updateTags) {
        // “替换”：所选集合成为这批学生的完整标签集合，按每人当前集合求差集
        const add = new Set<number>();
        const remove = new Set<number>();
        for (const row of targets) {
          const before = studentTagStore.of(row.id);
          for (const tagId of draftTags) if (!before.has(tagId)) add.add(tagId);
          for (const tagId of before) if (!draftTags.has(tagId)) remove.add(tagId);
        }
        if (add.size > 0 || remove.size > 0) {
          await studentTagStore.apply(ids, [...add], [...remove]);
        }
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

          {#if single}
            <div class="field form">
              <span class="label">班级</span>
              <ClassPicker value={draftClass} onselect={(id) => (draftClass = id)} />
            </div>
            <div class="field form">
              <span class="label">标签</span>
              <TagPicker selected={draftTags} ontoggle={toggleTag} />
            </div>
          {:else}
            <div class="field form">
              <label class="field-check">
                <input bind:checked={updateClass} type="checkbox" />
                班级
              </label>
              <ClassPicker disabled={!updateClass} value={draftClass} onselect={(id) => (draftClass = id)} />
            </div>
            <div class="field form">
              <label class="field-check">
                <input bind:checked={updateTags} type="checkbox" />
                标签
              </label>
              <TagPicker disabled={!updateTags} selected={draftTags} ontoggle={toggleTag} />
              {#if updateTags}
                <p class="hint">选中的标签会替换这些学生的全部标签。</p>
              {/if}
            </div>
          {/if}
        </div>
      {/if}

      <div class="button-group">
        <button class="button" disabled={isSaving} onclick={requestClose} type="button">取消</button>
        {#if targets.length > 0}
          <button class="button yes" disabled={single ? !canSaveSingle : !canSaveMulti} type="submit">
            {isSaving ? "保存中..." : "保存"}
          </button>
        {/if}
      </div>
    </form>
  </div>
{/if}

<style>
  .edit-dialog {
    width: min(38rem, 85vw);
    max-height: 85%;
  }

  .field-check {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    color: var(--text-color-content);
    font-size: var(--font-size-sm);
    cursor: pointer;
  }
</style>
