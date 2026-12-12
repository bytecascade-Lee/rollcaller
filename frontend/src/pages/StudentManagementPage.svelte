<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte";
  import {deletedStudentStore} from "$stores/deletedStudentStore.svelte";
  import {classStore} from "$stores/classStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import ClassChip from "$components/common/ClassChip.svelte";
  import TagChip from "$components/common/TagChip.svelte";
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
    BoxArrowUpIcon,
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
  import {appDomain} from "$routing/app/domain.svelte";

  let selected = $state<Set<bigint>>(new Set());
  let {
    active = $bindable(false),
    overlays,
  }: {
    active?: boolean;
    /** 本页可见的落点表（类型收窄到本页子树：写别的页的名字编译报错） */
    overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>;
  } = $props();
  /** 导入工作区盖住整页时，被盖住的工具栏与表格不该再能 Tab 进去 */
  const importOpen = $derived(appDomain.chain.includes(AppEntry.importStudent));
  let searchQuery = $state("");
  let sortKey = $state("");
  let isAsc = $state(true);
  let display = $derived(
    [...studentStore.students]
      .filter((student) => scopeStore.matchesClass(student.class_id))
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
   * 表头全选，只作用于当前可见的行，且保留被隐藏的选中项。、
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

  /** 修改后离开当前班级范围的人数：只提示，不把行留在列表里假装筛选没发生 */
  let movedNotice = $state(0);

  function handleChanged(ids: number[]) {
    movedNotice = ids.filter((id) => {
      const student = studentStore.get(id);
      return student != null && !scopeStore.matchesClass(student.class_id);
    }).length;
  }

  // 范围一换，上一条提示就过期了
  $effect(() => {
    void scopeStore.classIds;
    movedNotice = 0;
  });

  // 首次激活本页时拉一次已删除学生
  $effect(() => {
    if (active && !deletedStudentStore.loadedOnce) void deletedStudentStore.load();
  });
</script>

<!-- 页面根节点由 .content > * 提供布局与激活态；`position: relative` 也让这一层成为
     页内工作区（导入）的定位基准 —— 工作区必须是它的子节点，`inset: 0` 才只盖住本页 -->
<div class:active>
  <div class="toolbar" inert={importOpen}>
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
        aria-label={selectedIds.length === 1 ? "修改学生" : "批量修改学生"}
        class="icon-button"
        disabled={selectedIds.length == 0}
        onclick={() => appNavigate.enter(AppEntry.editStudent, selectedIds)}
        title={selectedIds.length === 1
          ? "修改学生"
          : selectedIds.length > 1
            ? `批量修改 ${selectedIds.length} 名学生`
            : "修改学生"}
      >
        <PencilIcon size="24" />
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
        disabled={studentStore.isLoading || studentStore.students.length === 0}
        onclick={() =>
          appNavigate.enter(AppEntry.exportStudent, {
            filtered: display.map((student) => Number(student.id)),
            selected: selectedIds,
          })}
        title="导出学生"
      >
        <FileArrowDownIcon size="24" />
      </button>
      <span aria-hidden="true" class="divider"></span>
      <button
        aria-label="删除学生"
        class="icon-button"
        disabled={selectedIds.length == 0}
        onclick={() => appNavigate.enter(AppEntry.deleteStudent, selectedIds)}
        title="删除学生"
      >
        <TrashIcon size="24" />
      </button>
      {#if deletedCount > 0}
        <button
          aria-label="恢复已删除学生"
          class="icon-button"
          onclick={() => appNavigate.enter(AppEntry.restoreStudent)}
          title="恢复已删除学生"
        >
          <BoxArrowUpIcon size="24" />
        </button>
      {/if}
      <span aria-hidden="true" class="divider"></span>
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

  {#if movedNotice > 0}
    <p class="scope-notice">已移出当前视图 {movedNotice} 名</p>
  {/if}

  <div class="table" inert={importOpen}>
    <table>
      <thead>
        <tr>
          <th>
            <input
              type="checkbox"
              checked={display.length > 0 && displaySelectedCount == display.length}
              indeterminate={displaySelectedCount > 0 && displaySelectedCount < display.length}
              onchange={selectAll}
              style:visibility={studentStore.students.length > 0 ? "visible" : "hidden"}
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
          <th>班级</th>
          <th>标签</th>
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
            <tr class="placeholder"><td colspan={8}></td></tr>
          {/each}
        {:else if display.length == 0}
          <tr>
            <td class="empty" colspan={8}>
              {#if searchQuery && studentStore.students.length > 0}
                <MagnifyingGlassIcon size="28" weight="duotone" />
                <p class="title">没有匹配「{searchQuery}」的学生</p>
                <p class="detail">换个学号或姓名再试一试</p>
              {:else if scopeStore.isActive && studentStore.students.length > 0}
                <UsersIcon size="28" weight="duotone" />
                <p class="title">当前范围下没有学生</p>
                <p class="detail">左下角可以调整班级与标签范围</p>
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
            {@const tags = studentTagStore.idsOf(student.id)}
            <tr>
              <td>
                <input type="checkbox" checked={liveSelected.has(student.id)} onchange={() => select(student.id)} />
              </td>
              <td>{index + 1}</td>
              <td>{student.name}</td>
              <td>{student.student_no}</td>
              <td class="cell-class">
                <ClassChip color={classStore.color(student.class_id)} name={classStore.name(student.class_id)} />
              </td>
              <td class="cell-tags">
                {#if tags.length === 0}
                  <span class="muted">—</span>
                {:else}
                  <span class="tag-list" title={tags.map((id) => tagStore.name(id)).join("、")}>
                    {#each tags.slice(0, 2) as tagId (tagId)}
                      <TagChip color={tagStore.color(tagId)} name={tagStore.name(tagId)} />
                    {/each}
                    {#if tags.length > 2}
                      <span class="tag-more">+{tags.length - 2}</span>
                    {/if}
                  </span>
                {/if}
              </td>
              <td>{DateTimeUtils.format(student.created_at)}</td>
              <td>{DateTimeUtils.format(student.updated_at)}</td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>

  <!-- 导入工作区必须挂在这一层里面：它是本页唯一按 `inset: 0` 铺满的浮层，
       父节点没有定位就成了「铺满窗口」，标题栏、侧边栏、底栏会一起被盖掉 -->
  <ImportStudents {overlays} />
</div>

<SingleCreateStudent {overlays} />
<EditStudent {overlays} onchanged={handleChanged} />
<DeleteStudents {overlays} />
<RestoreStudents {overlays} />
<ExportStudents {overlays} />

<style>
  .scope-notice {
    margin: 0;
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
  }

  .cell-class {
    max-width: 9rem;
  }

  .cell-tags {
    max-width: 13rem;
    text-align: left;
  }

  .tag-list {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xxs);
    max-width: 100%;
    overflow: hidden;
  }

  .tag-list :global(.tag-chip) {
    max-width: 5.5rem;
  }

  .tag-more {
    flex: none;
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    font-variant-numeric: tabular-nums;
  }

  .muted {
    color: var(--text-color-placeholder);
  }
</style>
