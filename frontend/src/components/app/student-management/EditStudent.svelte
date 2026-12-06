<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName, StudentSingleUpdate, StudentTable} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {StudentCommand} from "$commands";
  import {DateTimeUtils} from "$utils";
  import {appNavigate} from "$routing/app/navigate";
  import {WarningCircleIcon} from "phosphor-svelte";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  let targetId = $state<number | null>(null);
  let isVisible = $state(false);
  let draft = $state<{student_no: string; name: string} | null>(null);
  let editResult = $state<StudentSingleUpdate | undefined>(undefined);
  let isSaving = $state(false);

  let target = $state<StudentTable | null>(null);

  let canSave = $derived(draft != null && draft.student_no.trim() !== "" && draft.name.trim() !== "");
  /** 学号字段的错误态：冲突指的正是学号，提示就落在它下面 */
  let noFieldInvalid = $derived(editResult?.type === "Conflict");

  /** 把派生出来的行拷进草稿 */
  $effect(() => {
    if (draft !== null) return;
    const row = target;
    if (row) draft = {student_no: row.student_no, name: row.name};
  });

  function open(id: number | undefined) {
    if (studentStore.students.length === 0) void studentStore.load();
    if (id == null) return;
    target = studentStore.get(id);
    draft = null;
    editResult = undefined;
    isSaving = false;
    isVisible = true;
  }

  function close() {
    isVisible = false;
    targetId = null;
    draft = null;
    editResult = undefined;
    isSaving = false;
  }

  function requestClose() {
    appNavigate.leave(AppEntry.editStudent);
  }

  async function doEdit() {
    if (!target || !draft || !canSave || isSaving) return;
    const student_no = draft.student_no.trim();
    const name = draft.name.trim();
    try {
      isSaving = true;
      editResult = await StudentCommand.update({id: target.id, student_no, name});
      if (editResult.type == "Update") {
        studentStore.upsert(editResult.data);
        requestClose();
      }
      // Conflict：保持弹窗打开，提示用户修改学号或姓名后重试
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
  <!-- 点遮罩关闭，点弹窗内部不关：用 target 判定，弹窗本身不必再拦事件 -->
  <div class="overlay" onclick={(e) => e.target === e.currentTarget && requestClose()}>
    <form
      class="dialog"
      onsubmit={(e) => {
        e.preventDefault();
        doEdit();
      }}
    >
      <h3 class="title">修改学生</h3>
      {#if draft == null}
        <p class="subtitle">
          {#if studentStore.isLoading}
            正在加载学生数据...
          {:else}
            未找到 id 为 {targetId} 的学生，可能已被删除
          {/if}
        </p>
        <div class="button-group">
          <button type="button" class="button" onclick={requestClose}> 关闭 </button>
        </div>
      {:else}
        <div class="fields">
          <div class="field form">
            <span class="label">学号</span>
            <input
              type="text"
              bind:value={draft.student_no}
              aria-invalid={noFieldInvalid}
              aria-describedby={noFieldInvalid ? "student-no-error" : undefined}
              oninput={() => {
                if (editResult) editResult = undefined;
              }}
            />
            {#if editResult && editResult.type === "Conflict"}
              {@const createdAt = DateTimeUtils.format(editResult.data.created_at)}
              <p class="field error" id="student-no-error">
                <WarningCircleIcon size="14" weight="fill" />
                <span>该学号已被 <b>{editResult.data.name}</b> 使用（创建于 {createdAt}）</span>
              </p>
            {/if}
          </div>
          <div class="field form">
            <span class="label">姓名</span>
            <input
              type="text"
              bind:value={draft.name}
              oninput={() => {
                if (editResult) editResult = undefined;
              }}
            />
          </div>
        </div>
        <div class="button-group">
          <button type="button" class="button" onclick={requestClose} disabled={isSaving}> 取消 </button>
          <button type="submit" class="button yes" disabled={isSaving || !canSave}>
            {isSaving ? "保存中..." : "保存"}
          </button>
        </div>
      {/if}
    </form>
  </div>
{/if}
