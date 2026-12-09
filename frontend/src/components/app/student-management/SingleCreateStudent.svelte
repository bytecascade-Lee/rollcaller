<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import type {Student, StudentOverlayName, StudentSingleCreateResult} from "$types";
  import {format} from "$utils/DateTimeUtils";
  import {RecordCommand, StudentCommand} from "$commands";
  import type {EntryRegistry} from "$routing/registry";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {appNavigate} from "$routing/app/navigate";
  import {WarningCircleIcon} from "phosphor-svelte";
  import {recordStore} from "$stores";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  let newStudent = $state<Student>({
    id: null,
    student_no: "",
    name: "",
  });
  let result = $state<StudentSingleCreateResult | null>(null);
  let isCreating = $state(false);
  let isVisible = $state(false);

  let canSubmit = $derived(newStudent.student_no.trim() !== "" && newStudent.name.trim() !== "");
  let noFieldInvalid = $derived(result?.type === "ActiveExists" || result?.type === "Conflict");

  function resetForm() {
    result = null;
    isCreating = false;
  }

  function open() {
    resetForm();
    isVisible = true;
  }

  function close() {
    isVisible = false;
    resetForm();
  }

  function requestClose() {
    appNavigate.leave(AppEntry.createStudent);
  }

  async function doCreate(override: boolean | null) {
    newStudent.student_no = newStudent.student_no.trim();
    newStudent.name = newStudent.name.trim();
    if (!canSubmit || isCreating) return;

    try {
      isCreating = true;
      result = await StudentCommand.create({...newStudent}, override);
      switch (result.type) {
        case "Insert":
        case "Restore":
        case "Override": {
          // 写入成功：更新列表，清空输入，便于连续录入下一位学生
          studentStore.upsert(result.data);
          let record = await RecordCommand.list_by_student_nos([result.data.student_no]);
          if (record.length == 1) {
            recordStore.upsert(record[0]);
          }
          newStudent.student_no = "";
          newStudent.name = "";
          break;
        }
        case "Retain":
          // 用户选择保留原（已删除）记录：该学号不可再用，清空学号引导换号重录
          newStudent.student_no = "";
          break;
        case "ActiveExists":
        case "Conflict":
          // 保留输入，交由用户修改学号或做出决策
          break;
      }
    } catch (e) {
      messageStore.show(e);
    } finally {
      isCreating = false;
    }
  }

  $effect(() => {
    overlays.register(AppEntry.createStudent, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.createStudent);
  });
</script>

{#if isVisible}
  <!-- 点击遮罩不可关闭，确保不会误触 -->
  <div class="overlay">
    <form
      class="dialog"
      onsubmit={(e) => {
        e.preventDefault();
        doCreate(null);
      }}
    >
      <h3 class="title">添加学生</h3>

      <div class="fields">
        <div class="field form">
          <span class="label">学号</span>
          <!-- svelte-ignore a11y_autofocus -->
          <input
            type="text"
            bind:value={newStudent.student_no}
            placeholder="如 1097260001"
            autofocus
            aria-invalid={noFieldInvalid}
            aria-describedby={noFieldInvalid ? "student-no-error" : undefined}
          />
          {#if result && result.type === "ActiveExists"}
            <p class="error" id="student-no-error">
              <WarningCircleIcon size="14" weight="fill" />
              <span>该学号已被 <b>{result.data.name}</b> 使用，创建于 {format(result.data.created_at)}</span>
            </p>
          {:else if result && result.type === "Conflict"}
            <p class="error" id="student-no-error">
              <WarningCircleIcon size="14" weight="fill" />
              <span>该学号的原记录姓名是「<b>{result.data.name}</b>」，已被删除</span>
            </p>
          {/if}
        </div>

        <div class="field form">
          <span class="label">姓名</span>
          <input type="text" bind:value={newStudent.name} placeholder="如 张三" />
          {#if result && result.type === "Conflict"}
            <p class="hint">覆盖后将用「{newStudent.name}」恢复这条记录，原姓名不可保留</p>
          {/if}
        </div>
      </div>

      <!-- 成功/已恢复/已保留：一行说明，不占字段位置 -->
      {#if result && result.type === "Insert"}
        <p class="subtitle">已添加 {result.data.name}，可继续录入下一位。</p>
      {:else if result && result.type === "Restore"}
        <p class="subtitle">该学号曾存在且已删除，已自动恢复原记录。</p>
      {:else if result && result.type === "Override"}
        <p class="subtitle">已用「{result.data.name}」覆写并恢复。</p>
      {:else if result && result.type === "Retain"}
        <p class="subtitle">已保留原记录，请更换学号后重新添加。</p>
      {/if}

      <div class="button-group">
        <button type="button" class="button" onclick={requestClose} disabled={isCreating}> 取消 </button>
        {#if result && result.type === "Conflict"}
          <button type="button" class="button" onclick={() => doCreate(false)} disabled={isCreating}>
            保留原记录
          </button>
          <button type="button" class="button yes" onclick={() => doCreate(true)} disabled={isCreating}>
            {isCreating ? "处理中..." : "覆盖并恢复"}
          </button>
        {:else}
          <button type="submit" class="button yes" disabled={isCreating || !canSubmit}>
            {isCreating ? "提交中..." : "确定"}
          </button>
        {/if}
      </div>
    </form>
  </div>
{/if}
