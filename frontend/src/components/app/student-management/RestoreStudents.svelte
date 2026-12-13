<script lang="ts">
  // [ERROR]: 若学生属于已归档的班级，在恢复的时候，会恢复到默认班级，需要修复此问题。
  import {recordStore} from "$stores";
  import {deletedStudentStore} from "$stores/deletedStudentStore.svelte.js";
  import {messageStore} from "$stores/messageStore.svelte.js";
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {classStore} from "$stores/classStore.svelte";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {StudentCommand} from "$commands";
  import {appNavigate} from "$routing/app/navigate";
  import {DateTimeUtils, IdUtils} from "$utils";
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import {ArchiveIcon, ArrowDownIcon, ArrowsDownUpIcon, ArrowUpIcon} from "phosphor-svelte";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  type SortKey = "name" | "student_no" | "deleted_at";

  let isVisible = $state(false);
  let selected = $state<Set<bigint>>(new Set());
  /** 默认最近删除的排最前 */
  let sortKey = $state<SortKey>("deleted_at");
  let isAsc = $state(false);
  let isRestoring = $state(false);
  /** 上一次恢复的条数，仅用于行内反馈 */
  let restoredCount = $state(0);
  /** 原班级已归档的学生：恢复后落到哪个活跃班级 */
  let restoreClasses = $state<Record<string, bigint>>({});

  function isArchivedClass(student: {class_id: bigint}) {
    return classStore.get(student.class_id)?.is_archived === 1;
  }

  function restoreClassOf(student: {id: bigint}) {
    return restoreClasses[String(student.id)] ?? IdUtils.fromNumber(0);
  }

  /** 已删除列表一个人都没有：表头复选框没有意义，隐藏但仍占列宽 */
  let hasRows = $derived(deletedStudentStore.students.length > 0);

  let display = $derived(
    [...deletedStudentStore.students].sort((a, b) => {
      const valA = a[sortKey];
      const valB = b[sortKey];
      let cmp: number;
      if (sortKey === "deleted_at") {
        const x = valA ?? "";
        const y = valB ?? "";
        cmp = x < y ? -1 : x > y ? 1 : 0;
      } else {
        cmp = String(valA).localeCompare(String(valB), "zh-Hans-CN");
      }
      return isAsc ? cmp : -cmp;
    }),
  );

  let liveSelected = $derived.by(() => {
    const existing = new Set(deletedStudentStore.students.map((student) => student.id));
    return new Set([...selected].filter((id) => existing.has(id)));
  });

  let displaySelectedCount = $derived(display.filter((student) => liveSelected.has(student.id)).length);
  let hasArchivedClass = $derived(display.some((student) => isArchivedClass(student)));

  let restoreLabel = $derived(
    isRestoring ? "处理中..." : liveSelected.size > 0 ? `恢复选中（${liveSelected.size}）` : "恢复选中",
  );

  function sort(key: SortKey) {
    if (sortKey === key) {
      isAsc = !isAsc;
    } else {
      sortKey = key;
      isAsc = key !== "deleted_at";
    }
    restoredCount = 0;
  }

  function select(id: bigint) {
    if (selected.has(id)) {
      let set = new Set(selected);
      set.delete(id);
      selected = set;
    } else {
      selected = new Set([...selected, id]);
    }
    restoredCount = 0;
  }

  function selectAll() {
    if (display.length > 0 && displaySelectedCount === display.length) {
      const rest = new Set(selected);
      for (const student of display) rest.delete(student.id);
      selected = rest;
    } else {
      selected = new Set([...selected, ...display.map((student) => student.id)]);
    }
    restoredCount = 0;
  }

  function open() {
    selected = new Set();
    restoredCount = 0;
    restoreClasses = {};
    // 页面激活时已拉过一次则复用；只有在从没加载过（例如恢复入口先于激活被地址直达）时才补一次
    if (!deletedStudentStore.loadedOnce) void deletedStudentStore.load();
    if (!classStore.loadedOnce) void classStore.load();
    isVisible = true;
  }

  function close() {
    isVisible = false;
  }

  function requestClose() {
    appNavigate.leave(AppEntry.restoreStudent);
  }

  async function doRestore() {
    if (isRestoring || liveSelected.size === 0) return;
    if (!classStore.loadedOnce) await classStore.load();
    const ids = [...liveSelected];
    const assignments = ids.flatMap((id) => {
      const student = deletedStudentStore.students.find((row) => row.id === id);
      if (!student || !isArchivedClass(student)) return [];
      return [{student_id: id, class_id: restoreClassOf(student)}];
    });
    isRestoring = true;
    try {
      await StudentCommand.restore(ids, assignments);
      deletedStudentStore.remove(ids);
      selected = new Set();
      restoreClasses = {};
      restoredCount = ids.length;
      await studentStore.load();
      await recordStore.load();
      // `student_tag_list` 只返回活跃学生的边：软删时边不动，恢复后必须重拉
      await studentTagStore.load();
    } catch (e) {
      messageStore.show(e);
    } finally {
      isRestoring = false;
    }
  }

  $effect(() => {
    overlays.register(AppEntry.restoreStudent, {
      open,
      close,
    });
    return () => overlays.unregister(AppEntry.restoreStudent);
  });
</script>

{#if isVisible}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={requestClose}>
    <div class="dialog wide" onclick={(e) => e.stopPropagation()}>
      <h3 class="title">恢复已删除学生</h3>
      <p class="subtitle">
        恢复后，该学生的历史点名记录会一并回到记录页。
        {#if hasArchivedClass}
          原班级已归档的学生，请在「班级」列选择恢复后的活跃班级。
        {/if}
      </p>

      <div class="table">
        <table>
          <thead>
            <tr>
              <th>
                <input
                  type="checkbox"
                  checked={display.length > 0 && displaySelectedCount == display.length}
                  indeterminate={displaySelectedCount > 0 && displaySelectedCount < display.length}
                  onchange={selectAll}
                  style:visibility={hasRows ? "visible" : "hidden"}
                />
              </th>
              <th>序号</th>
              <th class="sortable" onclick={() => sort("name")}>
                姓名
                {#if sortKey === "name"}
                  {#if isAsc}
                    <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
                  {:else}
                    <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
                  {/if}
                {:else}
                  <ArrowsDownUpIcon size="14" />
                {/if}
              </th>
              <th class="sortable" onclick={() => sort("student_no")}>
                学号
                {#if sortKey === "student_no"}
                  {#if isAsc}
                    <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
                  {:else}
                    <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
                  {/if}
                {:else}
                  <ArrowsDownUpIcon size="14" />
                {/if}
              </th>
              <th>班级</th>
              <th class="sortable" onclick={() => sort("deleted_at")}>
                删除时间
                {#if sortKey === "deleted_at"}
                  {#if isAsc}
                    <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
                  {:else}
                    <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
                  {/if}
                {:else}
                  <ArrowsDownUpIcon size="14" />
                {/if}
              </th>
            </tr>
          </thead>
          <tbody>
            {#if deletedStudentStore.isLoading && !deletedStudentStore.loadedOnce}
              {#each Array(5) as _, i (i)}
                <tr class="placeholder">
                  <td colspan={6}></td>
                </tr>
              {/each}
            {:else if display.length == 0}
              <tr>
                <td class="empty" colspan={6}>
                  <ArchiveIcon size="28" weight="duotone" />
                  <p class="title">没有已删除的学生</p>
                  <p class="detail">被删除的学生会暂存在这里，可以随时找回。</p>
                  <p class="detail">工具栏的恢复入口已被隐藏，关闭本页后直到再有学生被删除时才能打开。</p>
                </td>
              </tr>
            {:else}
              {#each display as student, index (student.id)}
                <tr>
                  <td>
                    <input type="checkbox" checked={liveSelected.has(student.id)} onchange={() => select(student.id)} />
                  </td>
                  <td>{index + 1}</td>
                  <td>{student.name}</td>
                  <td>{student.student_no}</td>
                  <td>
                    <ClassIcon
                      color={classStore.color(student.class_id)}
                      fontSize={12}
                      name={classStore.name(student.class_id) || "?"}
                      radius={5}
                      size={20}
                    />
                  </td>
                  <td>{student.deleted_at ? DateTimeUtils.format(student.deleted_at) : "—"}</td>
                </tr>
              {/each}
            {/if}
          </tbody>
        </table>
      </div>

      {#if restoredCount > 0}
        <p class="text restored">已恢复 {restoredCount} 名学生，可在记录页看到他们的历史点名记录。</p>
      {/if}

      <div class="button-group">
        <button type="button" class="button" onclick={requestClose}>取消</button>
        {#if display.length > 0}
          <button
            type="button"
            class="button yes"
            onclick={doRestore}
            disabled={liveSelected.size === 0 || isRestoring}
          >
            {restoreLabel}
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .dialog.wide {
    height: 80%;
    max-height: 80%;
  }

  .restored {
    margin: 0;
    color: var(--color-primary);
    font-size: var(--font-size-sm);
  }
</style>
