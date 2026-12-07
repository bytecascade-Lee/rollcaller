<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte";
  import {deletedStudentStore} from "$stores/deletedStudentStore.svelte";
  import {DateTimeUtils} from "$utils";
  import SingleCreateStudent from "$components/app/student-management/SingleCreateStudent.svelte";
  import DeleteStudents from "$components/app/student-management/DeleteStudents.svelte";
  import RestoreStudents from "$components/app/student-management/RestoreStudents.svelte";
  import ImportStudents from "$components/app/student-management/ImportStudents.svelte";
  import {
    ArrowClockwiseIcon,
    ArrowDownIcon,
    ArrowsDownUpIcon,
    ArrowUpIcon,
    ClockClockwiseIcon,
    FileArrowDownIcon,
    FileArrowUpIcon,
    MagnifyingGlassIcon,
    PencilIcon,
    PencilSimpleIcon,
    PlusIcon,
    TrashIcon,
    UsersIcon,
  } from "phosphor-svelte";
  import type {EntryRegistry} from "$routing/registry";
  import type {StudentOverlayName} from "$types";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import EditStudent from "$components/app/student-management/EditStudent.svelte";
  import ExportStudents from "$components/app/student-management/ExportStudents.svelte";
  import {appNavigate} from "$routing/app/navigate";

  let selected = $state<Set<bigint>>(new Set());
  let {
    active = $bindable(false),
    overlays,
  }: {
    active?: boolean;
    /** 本页可见的落点表（类型收窄到本页子树：写别的页的名字编译报错） */
    overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>;
  } = $props();
  let searchQuery = $state("");
  let sortKey = $state("");
  let isAsc = $state(true);
  let display = $derived(
    [...studentStore.students]
      .filter(
        (student) =>
          student.name.toLowerCase().includes(searchQuery) || student.student_no.toLowerCase().includes(searchQuery),
      )
      .sort((a, b) => {
        if (!sortKey) return 0;
        const key = sortKey as "name" | "student_no" | "created_at" | "updated_at";
        const valA = a[key];
        const valB = b[key];
        let cmp: number;
        if (key === "created_at" || key === "updated_at") {
          const x = String(valA),
            y = String(valB);
          cmp = x < y ? -1 : x > y ? 1 : 0;
        } else if (typeof valA === "string" && typeof valB === "string") {
          cmp = valA.localeCompare(valB, "zh-Hans-CN");
        } else if (typeof valA === "number" && typeof valB === "number") {
          cmp = valA - valB;
        } else {
          cmp = 0;
        }
        return isAsc ? cmp : -cmp;
      }),
  );

  /**
   * 生效的选择集：按"学生仍然存在"过滤。
   *
   * 于是删除后自动消失 —— 不必靠"记得调用 clear()"来消除悬空 id；
   * "载荷里的 id 已不存在"也随之退化为普通情况，而不是特例。
   */
  let liveSelected = $derived.by(() => {
    const existing = new Set(studentStore.students.map((student) => student.id));
    return new Set([...selected].filter((id) => existing.has(id)));
  });

  /** 只用于渲染勾选态与表头全选 */
  let displaySelectedCount = $derived(display.filter((student) => liveSelected.has(student.id)).length);

  function sort(key: string) {
    if (sortKey === key) {
      isAsc = !isAsc;
    } else {
      sortKey = key;
      isAsc = true;
    }
  }

  /** 空态里的两个主操作，走与工具栏相同的入口 */
  function startImport() {
    appNavigate.enter(AppEntry.importStudent);
  }

  function startCreate() {
    appNavigate.enter(AppEntry.createStudent);
  }

  function select(id: bigint) {
    if (selected.has(id)) {
      let set = new Set(selected);
      set.delete(id);
      selected = set;
    } else {
      selected = new Set([...selected, id]);
    }
  }

  /**
   * 表头全选：只作用于**当前可见**的行，且不丢掉看不见的选中项。
   *
   * 用 `displaySelectedCount` 判断"是否已全选可见行"，故与表头勾选态永远一致 ——
   * 旧实现作用于全体学生，带筛选时表头会撒谎。
   */
  function selectAll() {
    if (display.length > 0 && displaySelectedCount === display.length) {
      const rest = new Set(selected);
      for (const student of display) rest.delete(student.id);
      selected = rest;
    } else {
      selected = new Set([...selected, ...display.map((student) => student.id)]);
    }
  }

  /** 勾选集 → 载荷。载荷只装 id，行由弹窗按 id 从 store 实时取 */
  let selectedIds = $derived([...liveSelected].map(Number));

  let deletedCount = $derived(deletedStudentStore.students.length);

  // 首次激活本页时拉一次已删除学生
  $effect(() => {
    if (active && !deletedStudentStore.loadedOnce) void deletedStudentStore.load();
  });
</script>

<!-- 页面根节点由 .content > * 提供布局与激活态 -->
<div class:active>
  <div class="toolbar">
    <div class="icon-button-group">
      <button
        aria-label="添加学生"
        class="icon-button"
        disabled={studentStore.isLoading}
        onclick={() => appNavigate.enter(AppEntry.createStudent)}
        title="添加学生"
      >
        <PlusIcon size="24" />
      </button>
      <button
        aria-label="修改学生"
        class="icon-button"
        disabled={selectedIds.length != 1}
        onclick={() => appNavigate.enter(AppEntry.editStudent, selectedIds[0])}
        title="修改学生"
      >
        <PencilIcon size="24" />
      </button>
      <button
        aria-label="删除学生"
        class="icon-button"
        disabled={selectedIds.length == 0}
        onclick={() => appNavigate.enter(AppEntry.deleteStudent, selectedIds)}
        title="删除学生"
      >
        <TrashIcon size="24" />
      </button>
      <button
        aria-label="导入学生"
        class="icon-button"
        disabled={studentStore.isLoading}
        onclick={() => appNavigate.enter(AppEntry.importStudent)}
        title="导入学生"
      >
        <FileArrowUpIcon size="24" />
      </button>
      <button
        aria-label="导出学生"
        class="icon-button"
        data-anchor={AppEntry.exportStudent}
        disabled={studentStore.isLoading}
        onclick={() =>
          appNavigate.enter(AppEntry.exportStudent, {
            filtered: display.map((student) => Number(student.id)),
            selected: selectedIds,
          })}
        title="导出学生"
      >
        <FileArrowDownIcon size="24" />
      </button>
      <button
        aria-label={deletedCount > 0 ? `恢复已删除学生（${deletedCount}）` : "恢复已删除学生"}
        class="icon-button badge-anchor"
        onclick={() => appNavigate.enter(AppEntry.restoreStudent)}
        title="恢复已删除学生"
      >
        <ClockClockwiseIcon size="24" />
        {#if deletedCount > 0}
          <span aria-hidden="true" class="count-badge">{deletedCount}</span>
        {/if}
      </button>
      <button
        aria-label="刷新"
        class="icon-button"
        disabled={studentStore.isLoading}
        onclick={() => {
          void studentStore.load();
          // 已删除列表带着工具栏徽标的计数，刷新是一页之内的整体刷新
          void deletedStudentStore.load();
        }}
        title="刷新"
      >
        <ArrowClockwiseIcon size="24" />
      </button>
    </div>
    <div class="search">
      <MagnifyingGlassIcon size="18" />
      <input bind:value={searchQuery} disabled={studentStore.isLoading} placeholder="搜索学号或姓名" type="search" />
    </div>
  </div>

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
            />
          </th>
          <th>序号</th>
          <th class="sortable" onclick={() => sort("name")}>
            <PencilSimpleIcon size="14" weight="bold" />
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
            <PencilSimpleIcon size="14" weight="bold" />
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
          <th class="sortable" onclick={() => sort("created_at")}>
            创建时间
            {#if sortKey === "created_at"}
              {#if isAsc}
                <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
              {:else}
                <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
              {/if}
            {:else}
              <ArrowsDownUpIcon size="14" />
            {/if}
          </th>
          <th class="sortable" onclick={() => sort("updated_at")}>
            最后更新时间
            {#if sortKey === "updated_at"}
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
        {#if studentStore.isLoading && !studentStore.loadedOnce}
          {#each Array(5) as _, i (i)}
            <tr class="placeholder"><td colspan={6}></td></tr>
          {/each}
        {:else if display.length == 0}
          <tr>
            <td class="empty" colspan={6}>
              {#if searchQuery}
                <MagnifyingGlassIcon size="28" weight="duotone" />
                <p class="title">没有匹配「{searchQuery}」的学生</p>
                <p class="detail">换个学号或姓名再试一试</p>
              {:else}
                <UsersIcon size="28" weight="duotone" />
                <p class="title">还没有学生</p>
                <p class="detail">手动添加第一位学生，或者通过 Excel 文件导入一份名单</p>
                <div class="button-group">
                  <button class="button yes" onclick={startCreate}>添加学生</button>
                  <button class="button yes" onclick={startImport}>导入名单</button>
                </div>
              {/if}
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
              <td>{DateTimeUtils.format(student.created_at)}</td>
              <td>{DateTimeUtils.format(student.updated_at)}</td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>
</div>

<SingleCreateStudent {overlays} />
<EditStudent {overlays} />
<DeleteStudents {overlays} />
<RestoreStudents {overlays} />
<ImportStudents {overlays} />
<ExportStudents {overlays} />

<style>
  .badge-anchor {
    position: relative;
  }

  .count-badge {
    position: absolute;
    top: calc(var(--space-xxs) * -1);
    right: calc(var(--space-xxs) * -1);
    min-width: 18px;
    padding: 0 var(--space-xxs);
    border-radius: var(--radius-lg);
    background: var(--color-primary);
    color: var(--color-page);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
    line-height: 18px;
    text-align: center;
    pointer-events: none;
  }
</style>
