<script lang="ts">
  import AttendanceStatusBadge from "$components/app/record-history/AttendanceStatusBadge.svelte";
  import AttendanceStatusDialog from "$components/app/meta-management/AttendanceStatusDialog.svelte";
  import MetaDialog from "$components/app/meta-management/MetaDialog.svelte";
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import TagBadge from "$components/common/TagBadge.svelte";
  import {AttendanceStatusCommand, ClassCommand, TagCommand} from "$commands";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {classStore, DEFAULT_CLASS_ID} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import type {AttendanceStatus, ClassTable, TagTable} from "$types";
  import {DateTimeUtils} from "$utils";
  import {
    ArrowClockwiseIcon,
    ArrowUUpLeftIcon,
    PencilIcon,
    PlusIcon,
    TagIcon,
    TrashIcon,
    UsersIcon,
  } from "phosphor-svelte";

  let {active = false}: {active?: boolean} = $props();

  /** `ClassTable.id` 经 IPC 是 number；默认班级常量在仓库里是 bigint，比较前统一成 number */
  const DEFAULT_ID = Number(DEFAULT_CLASS_ID);

  type Section = "class" | "tag" | "status";
  type EditableKind = "class" | "tag";

  let section = $state<Section>("class");
  let selected = $state<Set<number>>(new Set());
  let createKind = $state<EditableKind | null>(null);
  let editTarget = $state<{kind: EditableKind; row: ClassTable | TagTable} | null>(null);
  /** status 为 null 表示新建 */
  let statusDialog = $state<{status: AttendanceStatus | null} | null>(null);
  let busy = $state(false);

  const rows = $derived<Array<ClassTable | TagTable | AttendanceStatus>>(
    section === "class" ? classStore.classes : section === "tag" ? tagStore.tags : attendanceStatusStore.all,
  );
  const liveSelected = $derived.by(() => {
    const existing = new Set(rows.map((row) => Number(row.id)));
    return new Set([...selected].filter((id) => existing.has(id)));
  });
  const selectedRows = $derived(rows.filter((row) => liveSelected.has(Number(row.id))));
  const selectedCount = $derived(selectedRows.length);
  /** 默认班级不参与勾选/归档；行内铅笔仍可直接编辑标签和普通班级 */
  const selectableRows = $derived(section === "class" ? rows.filter((row) => Number(row.id) !== DEFAULT_ID) : rows);
  const selectedSelectableCount = $derived(selectableRows.filter((row) => liveSelected.has(Number(row.id))).length);
  const allSelected = $derived(selectableRows.length > 0 && selectedSelectableCount === selectableRows.length);

  const isLoading = $derived(
    section === "class"
      ? classStore.isLoading
      : section === "tag"
        ? tagStore.isLoading
        : attendanceStatusStore.isLoading(),
  );
  const loadedOnce = $derived(
    section === "class"
      ? classStore.loadedOnce
      : section === "tag"
        ? tagStore.loadedOnce
        : attendanceStatusStore.all.length > 0,
  );
  const modalOpen = $derived(createKind !== null || editTarget !== null || statusDialog !== null);

  const canEdit = $derived(
    selectedCount === 1 && !(section === "status" && (selectedRows[0] as AttendanceStatus).is_deleted),
  );
  const canArchive = $derived(
    section === "class" && selectedCount === 1 && Number(selectedRows[0]?.id ?? DEFAULT_ID) !== DEFAULT_ID,
  );
  const statusRow = $derived(selectedRows[0] as AttendanceStatus | undefined);
  const canDelete = $derived(
    section === "tag" ? selectedCount >= 1 : section === "status" && selectedCount === 1 && !statusRow?.is_deleted,
  );

  const editTitle = $derived(
    selectedCount !== 1
      ? "先选中 1 行"
      : section === "status"
        ? (selectedRows[0] as AttendanceStatus).is_deleted
          ? "已删除，请先恢复"
          : "修改出勤状态"
        : section === "class"
          ? "修改班级"
          : "修改标签",
  );
  const archiveTitle = $derived(
    selectedCount === 0
      ? "先选择班级"
      : selectedCount > 1
        ? "归档或删除一次只能选一个班级"
        : Number(selectedRows[0].id) === DEFAULT_ID
          ? "默认班级不能归档或删除"
          : "归档或删除",
  );
  const deleteTitle = $derived(
    section === "status"
      ? selectedCount === 0
        ? "先选择出勤状态"
        : selectedCount > 1
          ? "一次只能删除一个出勤状态"
          : statusRow?.is_deleted
            ? "该状态已删除，请使用恢复"
            : "删除出勤状态"
      : selectedCount === 0
        ? "先选择标签"
        : selectedCount === 1
          ? "删除标签"
          : `删除选中的 ${selectedCount} 个标签`,
  );

  $effect(() => {
    if (!active) {
      // 页内弹窗不占地址：切走时直接丢弃草稿，回来不会神秘地重新弹出
      createKind = null;
      editTarget = null;
      statusDialog = null;
      return;
    }
    if (!classStore.loadedOnce) void classStore.load();
    if (!tagStore.loadedOnce) void tagStore.load();
    if (attendanceStatusStore.all.length === 0) void attendanceStatusStore.load();
  });

  function go(next: Section) {
    if (next === section) return;
    editTarget = null;
    selected = new Set();
    section = next;
  }

  function toggle(id: number) {
    const next = new Set(selected);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    selected = next;
  }

  function selectAll() {
    if (allSelected) {
      const rest = new Set(selected);
      for (const row of selectableRows) rest.delete(Number(row.id));
      selected = rest;
    } else {
      selected = new Set([...selected, ...selectableRows.map((row) => Number(row.id))]);
    }
  }

  function editRow(kind: EditableKind, row: ClassTable | TagTable) {
    editTarget = {kind, row};
  }

  function startEdit() {
    if (selectedCount !== 1) return;
    if (section === "status") {
      statusDialog = {status: selectedRows[0] as AttendanceStatus};
      return;
    }
    editTarget = {kind: section, row: selectedRows[0] as ClassTable | TagTable};
  }

  async function archiveSelected() {
    if (!canArchive || busy) return;
    const row = selectedRows[0] as ClassTable;
    const ok = await messageStore.confirm(
      `归档或删除班级「${classStore.displayName(row)}」？归档后不再出现在选择器里；有活跃学生时会被拒绝。`,
      {confirm: "归档或删除", cancel: "取消"},
    );
    if (!ok) return;
    busy = true;
    try {
      await ClassCommand.archive(Number(row.id));
      // 归档改变排序位置，整表重取，不在本地猜
      await classStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
      selected = new Set();
      editTarget = null;
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }

  async function deleteTags() {
    if (!canDelete || busy) return;
    const ok = await messageStore.confirm(
      `删除选中的 ${selectedCount} 个标签？标签会从所有学生身上移除，且不可撤销。`,
      {confirm: "删除", cancel: "取消"},
    );
    if (!ok) return;
    busy = true;
    try {
      for (const row of selectedRows) {
        await TagCommand.remove(Number(row.id));
        tagStore.remove(row.id);
        studentTagStore.forgetTag(row.id);
      }
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
      selected = new Set();
    } catch (e) {
      // 逐条调用，失败即停：已成功删掉的标签已从仓库移除，失败原文直接交给消息框
      messageStore.show(e);
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
    } finally {
      busy = false;
    }
  }

  async function deleteStatus() {
    if (!canDelete || busy || section !== "status") return;
    const row = statusRow;
    if (!row) return;
    const ok = await messageStore.confirm(`删除出勤状态「${row.name}」？历史记录会保留这个名字，可以随时恢复。`, {
      confirm: "删除",
      cancel: "取消",
    });
    if (!ok) return;
    busy = true;
    try {
      await AttendanceStatusCommand.remove(Number(row.id));
      await attendanceStatusStore.load();
      selected = new Set();
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }

  async function restoreStatus(row: AttendanceStatus) {
    if (busy) return;
    busy = true;
    try {
      await AttendanceStatusCommand.restore(Number(row.id));
      await attendanceStatusStore.load();
      selected = new Set();
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }

  async function refresh() {
    statusDialog = null;
    editTarget = null;
    selected = new Set();
    if (section === "class") {
      await classStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
    } else if (section === "tag") {
      await tagStore.load();
      await studentTagStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
    } else {
      await attendanceStatusStore.load();
    }
  }
</script>

<div class:active>
  <div class="toolbar" inert={modalOpen}>
    <div aria-label="基础数据" class="tabs" role="tablist">
      <button
        aria-selected={section === "class"}
        class="tab"
        class:active={section === "class"}
        onclick={() => go("class")}
        role="tab"
        type="button"
      >
        班级
      </button>
      <button
        aria-selected={section === "tag"}
        class="tab"
        class:active={section === "tag"}
        onclick={() => go("tag")}
        role="tab"
        type="button"
      >
        标签
      </button>
      <button
        aria-selected={section === "status"}
        class="tab"
        class:active={section === "status"}
        onclick={() => go("status")}
        role="tab"
        type="button"
      >
        出勤状态
      </button>
    </div>

    <div class="icon-button-group">
      <button
        aria-label={section === "class" ? "新建班级" : section === "tag" ? "新建标签" : "新建出勤状态"}
        class="icon-button"
        disabled={busy}
        onclick={() => {
          if (section === "status") statusDialog = {status: null};
          else createKind = section;
        }}
        title={section === "class" ? "新建班级" : section === "tag" ? "新建标签" : "新建出勤状态"}
      >
        <PlusIcon size="24" />
      </button>
      <button
        aria-label={editTitle}
        class="icon-button"
        disabled={!canEdit || busy}
        onclick={startEdit}
        title={editTitle}
      >
        <PencilIcon size="24" />
      </button>
      {#if section === "class"}
        <button
          aria-label={archiveTitle}
          class="icon-button danger"
          disabled={!canArchive || busy}
          onclick={() => void archiveSelected()}
          title={archiveTitle}
        >
          <TrashIcon size="24" />
        </button>
      {/if}
      {#if section === "tag"}
        <button
          aria-label={deleteTitle}
          class="icon-button danger"
          disabled={!canDelete || busy}
          onclick={() => void deleteTags()}
          title={deleteTitle}
        >
          <TrashIcon size="24" />
        </button>
      {/if}
      {#if section === "status"}
        <button
          aria-label={deleteTitle}
          class="icon-button danger"
          disabled={!canDelete || busy}
          onclick={() => void deleteStatus()}
          title={deleteTitle}
        >
          <TrashIcon size="24" />
        </button>
      {/if}
      <span aria-hidden="true" class="divider"></span>
      <button aria-label="刷新" class="icon-button" disabled={isLoading} onclick={() => void refresh()} title="刷新">
        <ArrowClockwiseIcon size="24" />
      </button>
    </div>
  </div>

  <div class="table" inert={modalOpen}>
    {#if section === "class"}
      <table>
        <thead>
          <tr>
            <th class="select-cell">
              <input
                checked={allSelected}
                disabled={selectableRows.length === 0}
                indeterminate={selectedSelectableCount > 0 && selectedSelectableCount < selectableRows.length}
                onchange={selectAll}
                type="checkbox"
              />
            </th>
            <th>序号</th>
            <th>图标</th>
            <th>班级</th>
            <th>创建时间</th>
            <th class="action-cell">操作</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={6}></td></tr>
            {/each}
          {:else if rows.length === 0}
            <tr>
              <td class="empty" colspan={6}>
                <UsersIcon size="28" weight="duotone" />
                <p class="title">还没有班级</p>
                <p class="detail">新建一个班级后，就可以把学生分进去。</p>
                <div class="button-group">
                  <button class="button yes" onclick={() => (createKind = "class")} type="button">新建班级</button>
                </div>
              </td>
            </tr>
          {:else}
            {#each rows as row, index (row.id)}
              {@const id = Number(row.id)}
              {@const archived = (row as ClassTable).is_archived === 1}
              <tr class:is-archived={archived}>
                <td class="select-cell">
                  {#if id === DEFAULT_ID}
                    <span class="readonly">—</span>
                  {:else}
                    <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                  {/if}
                </td>
                <td>{index + 1}</td>
                <td class="icon-cell">
                  <ClassIcon
                    color={row.color}
                    fontSize={13}
                    name={classStore.displayName(row as ClassTable)}
                    radius={6}
                    size={22}
                  />
                </td>
                <td class="name-cell">
                  <span class="name-wrap">
                    <span class="name" title={classStore.displayName(row as ClassTable)}>
                      {classStore.displayName(row as ClassTable)}
                    </span>
                    {#if id === DEFAULT_ID}
                      <span class="badge-soft">内置，不可修改</span>
                    {/if}
                    {#if archived}
                      <span class="badge-soft">已归档</span>
                    {/if}
                  </span>
                </td>
                <td>{DateTimeUtils.format((row as ClassTable).created_at)}</td>
                <td class="action-cell">
                  {#if id === DEFAULT_ID}
                    <span class="readonly">—</span>
                  {:else}
                    <button
                      aria-label="修改班级"
                      class="icon-button row-edit"
                      onclick={() => editRow("class", row as ClassTable)}
                      title="修改班级"
                      type="button"
                    >
                      <PencilIcon size="18" />
                    </button>
                  {/if}
                </td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    {:else if section === "tag"}
      <table>
        <thead>
          <tr>
            <th class="select-cell">
              <input
                checked={allSelected}
                disabled={selectableRows.length === 0}
                indeterminate={selectedSelectableCount > 0 && selectedSelectableCount < selectableRows.length}
                onchange={selectAll}
                type="checkbox"
              />
            </th>
            <th>序号</th>
            <th>标签</th>
            <th>创建时间</th>
            <th class="action-cell">操作</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={5}></td></tr>
            {/each}
          {:else if rows.length === 0}
            <tr>
              <td class="empty" colspan={5}>
                <TagIcon size="28" weight="duotone" />
                <p class="title">还没有标签</p>
                <p class="detail">标签用于跨班聚合，只影响点名范围。</p>
                <div class="button-group">
                  <button class="button yes" onclick={() => (createKind = "tag")} type="button">新建标签</button>
                </div>
              </td>
            </tr>
          {:else}
            {#each rows as row, index (row.id)}
              {@const id = Number(row.id)}
              <tr>
                <td class="select-cell">
                  <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                </td>
                <td>{index + 1}</td>
                <td class="name-cell">
                  <TagBadge color={row.color} name={row.name} />
                </td>
                <td>{DateTimeUtils.format((row as TagTable).created_at)}</td>
                <td class="action-cell">
                  <button
                    aria-label="修改标签"
                    class="icon-button row-edit"
                    onclick={() => editRow("tag", row as TagTable)}
                    title="修改标签"
                    type="button"
                  >
                    <PencilIcon size="18" />
                  </button>
                </td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    {:else}
      <table>
        <thead>
          <tr>
            <th class="select-cell">
              <input
                checked={allSelected}
                disabled={selectableRows.length === 0}
                indeterminate={selectedSelectableCount > 0 && selectedSelectableCount < selectableRows.length}
                onchange={selectAll}
                type="checkbox"
              />
            </th>
            <th>序号</th>
            <th>状态</th>
            <th>颜色</th>
            <th>创建时间</th>
            <th class="action-cell">操作</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={6}></td></tr>
            {/each}
          {:else}
            {#each rows as row, index (row.id)}
              {@const status = row as AttendanceStatus}
              <tr class:is-archived={status.is_deleted}>
                <td class="select-cell">
                  <input
                    checked={liveSelected.has(Number(status.id))}
                    onchange={() => toggle(Number(status.id))}
                    type="checkbox"
                  />
                </td>
                <td>{index + 1}</td>
                <td class="name-cell">
                  <span class="name-wrap">
                    <AttendanceStatusBadge id={Number(status.id)} />
                    {#if status.is_deleted}
                      <span class="badge-soft">已删除</span>
                    {/if}
                  </span>
                </td>
                <td>
                  <span class="swatches"><span class="swatch" style:background={status.color}></span></span>
                </td>
                <td>{DateTimeUtils.format(status.created_at)}</td>
                <td class="action-cell">
                  {#if status.is_deleted}
                    <button
                      aria-label="恢复出勤状态"
                      class="icon-button row-edit"
                      onclick={() => void restoreStatus(status)}
                      title="恢复出勤状态"
                      type="button"
                    >
                      <ArrowUUpLeftIcon size="18" />
                    </button>
                  {:else}
                    <button
                      aria-label="修改出勤状态"
                      class="icon-button row-edit"
                      onclick={() => (statusDialog = {status})}
                      title="修改出勤状态"
                      type="button"
                    >
                      <PencilIcon size="18" />
                    </button>
                  {/if}
                </td>
              </tr>
            {/each}
            <tr class="fallback-row">
              <td class="select-cell"><span class="readonly">—</span></td>
              <td>—</td>
              <td class="name-cell"><AttendanceStatusBadge id={0} /></td>
              <td>
                <span class="swatches">
                  <span class="swatch" style:background={attendanceStatusStore.fallback.color}></span>
                </span>
              </td>
              <td>—</td>
              <td class="action-cell"><span class="readonly">—</span></td>
            </tr>
          {/if}
        </tbody>
      </table>
    {/if}
  </div>

  {#if createKind !== null}
    <MetaDialog kind={createKind} onclose={() => (createKind = null)} />
  {/if}
  {#if editTarget !== null}
    <MetaDialog kind={editTarget.kind} onclose={() => (editTarget = null)} row={editTarget.row} />
  {/if}
  {#if statusDialog !== null}
    <AttendanceStatusDialog onclose={() => (statusDialog = null)} status={statusDialog.status} />
  {/if}
</div>

<style>
  .tabs {
    display: flex;
    align-self: stretch;
    gap: var(--space-lg);
  }

  .tab {
    position: relative;
    padding: 0 0 var(--space-xs);
    border: none;
    background: none;
    color: var(--text-color-secondary);
    font-family: inherit;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-medium);
    cursor: pointer;
    transition: color var(--transition-duration-fast) var(--transition-ease-in);
  }

  .tab:hover {
    color: var(--color-primary);
  }

  .tab.active {
    color: var(--color-primary);
    font-weight: var(--font-weight-bold);
  }

  .tab.active::after {
    content: "";
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    height: 2px;
    border-radius: var(--radius-xxs);
    background: var(--color-primary);
  }

  .select-cell {
    width: 4.5rem;
  }

  .icon-cell {
    width: 3rem;
    text-align: center;
  }

  .name-cell {
    text-align: center;
  }

  .name-wrap {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-xs);
    min-width: 0;
  }

  .name-wrap .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge-soft {
    flex: none;
    padding: 0 var(--space-xxs);
    border-radius: var(--radius-sm);
    background: var(--color-hover);
    color: var(--text-color-secondary);
    font-size: var(--font-size-xxs);
    font-weight: var(--font-weight-regular);
    white-space: nowrap;
  }

  .is-archived .name {
    color: var(--text-color-secondary);
  }

  .action-cell {
    width: 4.5rem;
  }

  .row-edit {
    width: 28px;
    height: 28px;
  }

  .swatches {
    display: inline-flex;
    gap: var(--space-xxs);
  }

  .swatch {
    width: 14px;
    height: 14px;
    border-radius: var(--radius-sm);
    box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.14);
  }

  .fallback-row {
    color: var(--text-color-secondary);
  }

  .readonly {
    color: var(--text-color-placeholder);
  }
</style>
