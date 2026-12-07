<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName, StudentTable} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {StudentCommand} from "$commands";
  import {appNavigate} from "$routing/app/navigate";
  import {recordStore} from "$stores";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  let isVisible = $state(false);
  let targets = $state<StudentTable[]>([]);
  let showDetails = $state(false);

  function open(ids: number[] | undefined) {
    if (studentStore.students.length === 0) void studentStore.load();
    if (!ids || ids.length === 0) return;
    targets = ids.map((id) => studentStore.get(id)).filter((student): student is StudentTable => student != null);
    showDetails = false;
    isVisible = true;
  }

  function close() {
    isVisible = false;
    showDetails = false;
  }

  function requestClose() {
    appNavigate.leave(AppEntry.deleteStudent);
  }

  async function doDelete() {
    if (targets.length === 0) return;
    try {
      const studentIds = targets.map((student) => student.id);
      const recordIds = recordStore.records
        .filter((record) => studentIds.includes(record.student_id))
        .map((record) => record.id);
      await StudentCommand.remove(studentIds);
      studentStore.remove(studentIds);
      recordStore.remove(recordIds);
      requestClose();
    } catch (e) {
      messageStore.show(e);
    }
  }

  $effect(() => {
    overlays.register(AppEntry.deleteStudent, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.deleteStudent);
  });
</script>

{#if isVisible}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={requestClose}>
    <div class="dialog" onclick={(e) => e.stopPropagation()}>
      <h3 class="title">删除学生</h3>
      <p class="text">确定删除这 {targets.length} 名学生吗？当前版本暂无恢复入口，删除后不可直接恢复。</p>
      <button type="button" class="detail-toggle" onclick={() => (showDetails = !showDetails)}>
        {showDetails ? "收起详细信息" : "查看详细信息"}
      </button>
      {#if showDetails}
        <ul class="detail-list">
          {#each targets as student (student.id)}
            <li class="text">{student.name}（{student.student_no}）</li>
          {/each}
        </ul>
      {/if}
      <div class="button-group">
        <button type="button" class="button" onclick={requestClose}>取消 </button>
        <button type="button" class="button error" onclick={doDelete}>删除 </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .detail-toggle {
    display: block;
    width: 100%;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .detail-list {
    max-height: 160px;
    margin: 0;
    padding: 0;
    list-style: none;
    overflow-y: auto;
  }
</style>
