<script lang="ts">
  import AttendanceStatusBadge from "$components/app/record-history/AttendanceStatusBadge.svelte";
  import AttendanceStatusDialog from "$components/app/meta-management/AttendanceStatusDialog.svelte";
  import CreateMetaDialog from "$components/app/meta-management/CreateMetaDialog.svelte";
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import {ClassCommand, TagCommand} from "$commands";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {classStore, DEFAULT_CLASS_ID} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import type {AttendanceStatus, ClassTable, TagTable} from "$types";
  import {DateTimeUtils} from "$utils";
  import {ArchiveIcon, ArrowClockwiseIcon, PencilIcon, PlusIcon, TagIcon, TrashIcon, UsersIcon} from "phosphor-svelte";

  let {active = false}: {active?: boolean} = $props();

  /** `ClassTable.id` 经 IPC 是 number；默认班级常量在仓库里是 bigint，比较前统一成 number */
  const DEFAULT_ID = Number(DEFAULT_CLASS_ID);

  type Section = "class" | "tag" | "status";
  type EditableKind = "class" | "tag";

  let section = $state<Section>("class");
  let selected = $state<Set<number>>(new Set());
  let editing = $state<{kind: EditableKind; id: number} | null>(null);
  let draftName = $state("");
  let draftColor = $state("#868e96");
  let createKind = $state<EditableKind | null>(null);
  let statusTarget = $state<AttendanceStatus | null>(null);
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
  const allSelected = $derived(rows.length > 0 && selectedCount === rows.length);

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
  const modalOpen = $derived(createKind !== null || statusTarget !== null);

  const canEdit = $derived(selectedCount === 1);
  const canArchive = $derived(
    section === "class" && selectedCount === 1 && Number(selectedRows[0]?.id ?? DEFAULT_ID) !== DEFAULT_ID,
  );
  const canDelete = $derived(section === "tag" && selectedCount >= 1);

  const editTitle = $derived(
    selectedCount !== 1
      ? "先选中 1 行"
      : section === "status"
        ? "修改出勤状态"
        : section === "class"
          ? "修改班级"
          : "修改标签",
  );
  const archiveTitle = $derived(
    selectedCount === 0
      ? "先选择班级"
      : selectedCount > 1
        ? "归档一次只能选一个班级"
        : Number(selectedRows[0].id) === DEFAULT_ID
          ? "默认班级不能归档"
          : "归档班级",
  );
  const deleteTitle = $derived(
    selectedCount === 0 ? "先选择标签" : selectedCount === 1 ? "删除标签" : `删除选中的 ${selectedCount} 个标签`,
  );

  $effect(() => {
    if (!active) {
      // 页内弹窗不占地址：切走时直接丢弃草稿，回来不会神秘地重新弹出
      createKind = null;
      statusTarget = null;
      editing = null;
      return;
    }
    if (!classStore.loadedOnce) void classStore.load();
    if (!tagStore.loadedOnce) void tagStore.load();
    if (attendanceStatusStore.all.length === 0) void attendanceStatusStore.load();
  });

  function go(next: Section) {
    if (next === section) return;
    editing = null;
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
      for (const row of rows) rest.delete(Number(row.id));
      selected = rest;
    } else {
      selected = new Set([...selected, ...rows.map((row) => Number(row.id))]);
    }
  }

  function isEditing(kind: EditableKind, id: number) {
    return editing !== null && editing.kind === kind && editing.id === id;
  }

  function startEdit() {
    if (selectedCount !== 1) return;
    if (section === "status") {
      statusTarget = selectedRows[0] as AttendanceStatus;
      return;
    }
    const row = selectedRows[0] as ClassTable | TagTable;
    editing = {kind: section, id: Number(row.id)};
    draftName =
      section === "class" && Number(row.id) === DEFAULT_ID ? classStore.displayName(row as ClassTable) : row.name;
    draftColor = row.color;
  }

  function cancelEdit() {
    editing = null;
  }

  async function saveEdit() {
    if (!editing || busy) return;
    busy = true;
    try {
      if (editing.kind === "class") {
        const current = classStore.get(editing.id);
        if (!current) return;
        const name = Number(current.id) === DEFAULT_ID ? current.name : draftName.trim();
        if (name === "") return;
        const row = await ClassCommand.update(editing.id, name, draftColor);
        classStore.upsert(row);
      } else {
        const name = draftName.trim();
        if (name === "") return;
        const row = await TagCommand.update(editing.id, name, draftColor);
        tagStore.upsert(row);
      }
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
      editing = null;
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }

  async function archiveSelected() {
    if (!canArchive || busy) return;
    const row = selectedRows[0] as ClassTable;
    const ok = await messageStore.confirm(
      `归档班级「${classStore.displayName(row)}」？归档后不再出现在选择器里；有活跃学生时会被拒绝。`,
      {confirm: "归档", cancel: "取消"},
    );
    if (!ok) return;
    busy = true;
    try {
      await ClassCommand.archive(Number(row.id));
      // 归档改变排序位置，整表重取，不在本地猜
      await classStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
      selected = new Set();
      editing = null;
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

  async function refresh() {
    editing = null;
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
      {#if section !== "status"}
        <button
          aria-label={section === "class" ? "新建班级" : "新建标签"}
          class="icon-button"
          disabled={busy}
          onclick={() => (createKind = section === "class" ? "class" : "tag")}
          title={section === "class" ? "新建班级" : "新建标签"}
        >
          <PlusIcon size="24" />
        </button>
      {/if}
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
          class="icon-button"
          disabled={!canArchive || busy}
          onclick={() => void archiveSelected()}
          title={archiveTitle}
        >
          <ArchiveIcon size="24" />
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
                indeterminate={selectedCount > 0 && selectedCount < rows.length}
                onchange={selectAll}
                type="checkbox"
              />
            </th>
            <th>班级</th>
            <th>创建时间</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={3}></td></tr>
            {/each}
          {:else if rows.length === 0}
            <tr>
              <td class="empty" colspan={3}>
                <UsersIcon size="28" weight="duotone" />
                <p class="title">还没有班级</p>
                <p class="detail">新建一个班级后，就可以把学生分进去。</p>
                <div class="button-group">
                  <button class="button yes" onclick={() => (createKind = "class")} type="button">新建班级</button>
                </div>
              </td>
            </tr>
          {:else}
            {#each rows as row (row.id)}
              {@const id = Number(row.id)}
              {@const archived = (row as ClassTable).is_archived === 1}
              <tr class:is-archived={archived}>
                <td class="select-cell">
                  {#if isEditing("class", id)}
                    <span class="row-actions">
                      <button class="link" disabled={busy} onclick={() => void saveEdit()} type="button">保存</button>
                      <button class="link cancel" disabled={busy} onclick={cancelEdit} type="button">取消</button>
                    </span>
                  {:else}
                    <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                  {/if}
                </td>
                <td class="name-cell">
                  {#if isEditing("class", id)}
                    <span class="edit-wrap">
                      <input aria-label="班级颜色" bind:value={draftColor} class="color-picker" type="color" />
                      <input
                        aria-label="班级名称"
                        bind:value={draftName}
                        class="edit-name"
                        disabled={id === DEFAULT_ID}
                        maxlength="32"
                        type="text"
                      />
                    </span>
                  {:else}
                    <span class="name-wrap">
                      <ClassIcon
                        color={row.color}
                        fontSize={13}
                        name={classStore.displayName(row as ClassTable)}
                        radius={6}
                        size={22}
                      />
                      <span class="name" title={classStore.displayName(row as ClassTable)}>
                        {classStore.displayName(row as ClassTable)}
                      </span>
                      {#if id === DEFAULT_ID}
                        <span class="badge-soft">内置</span>
                      {/if}
                      {#if archived}
                        <span class="badge-soft">已归档</span>
                      {/if}
                    </span>
                  {/if}
                </td>
                <td>{DateTimeUtils.format((row as ClassTable).created_at)}</td>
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
                indeterminate={selectedCount > 0 && selectedCount < rows.length}
                onchange={selectAll}
                type="checkbox"
              />
            </th>
            <th>标签</th>
            <th>创建时间</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={3}></td></tr>
            {/each}
          {:else if rows.length === 0}
            <tr>
              <td class="empty" colspan={3}>
                <TagIcon size="28" weight="duotone" />
                <p class="title">还没有标签</p>
                <p class="detail">标签用于跨班聚合，只影响点名范围。</p>
                <div class="button-group">
                  <button class="button yes" onclick={() => (createKind = "tag")} type="button">新建标签</button>
                </div>
              </td>
            </tr>
          {:else}
            {#each rows as row (row.id)}
              {@const id = Number(row.id)}
              <tr>
                <td class="select-cell">
                  {#if isEditing("tag", id)}
                    <span class="row-actions">
                      <button class="link" disabled={busy} onclick={() => void saveEdit()} type="button">保存</button>
                      <button class="link cancel" disabled={busy} onclick={cancelEdit} type="button">取消</button>
                    </span>
                  {:else}
                    <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                  {/if}
                </td>
                <td class="name-cell">
                  {#if isEditing("tag", id)}
                    <span class="edit-wrap">
                      <input aria-label="标签颜色" bind:value={draftColor} class="color-picker" type="color" />
                      <input
                        aria-label="标签名称"
                        bind:value={draftName}
                        class="edit-name"
                        maxlength="32"
                        type="text"
                      />
                    </span>
                  {:else}
                    <span class="name-wrap">
                      <span class="dot" style:background={row.color}></span>
                      <span class="name" title={row.name}>{row.name}</span>
                    </span>
                  {/if}
                </td>
                <td>{DateTimeUtils.format((row as TagTable).created_at)}</td>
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
              <input checked={allSelected} onchange={selectAll} type="checkbox" />
            </th>
            <th>状态</th>
            <th>配色</th>
            <th class="remark-cell">备注</th>
          </tr>
        </thead>
        <tbody>
          {#if isLoading && !loadedOnce}
            {#each Array(5) as _, i (i)}
              <tr class="placeholder"><td colspan={4}></td></tr>
            {/each}
          {:else}
            {#each rows as row (row.id)}
              {@const status = row as AttendanceStatus}
              <tr>
                <td class="select-cell">
                  <input checked={liveSelected.has(status.id)} onchange={() => toggle(status.id)} type="checkbox" />
                </td>
                <td><AttendanceStatusBadge id={status.id} /></td>
                <td>
                  <span class="swatches">
                    <span class="swatch" style:background={status.background}></span>
                    <span class="swatch" style:background={status.color}></span>
                  </span>
                </td>
                <td class="remark-cell" title={status.remark ?? ""}>{status.remark ?? ""}</td>
              </tr>
            {/each}
            <tr class="fallback-row">
              <td class="select-cell"><span class="readonly">—</span></td>
              <td><AttendanceStatusBadge id={0} /></td>
              <td>
                <span class="swatches">
                  <span class="swatch" style:background={attendanceStatusStore.fallback.background}></span>
                  <span class="swatch" style:background={attendanceStatusStore.fallback.color}></span>
                </span>
              </td>
              <td class="remark-cell">兜底：未知状态的显示</td>
            </tr>
          {/if}
        </tbody>
      </table>
    {/if}
  </div>

  {#if createKind !== null}
    <CreateMetaDialog kind={createKind} onclose={() => (createKind = null)} />
  {/if}
  {#if statusTarget !== null}
    <AttendanceStatusDialog onclose={() => (statusTarget = null)} status={statusTarget} />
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

  .name-cell {
    text-align: left;
  }

  .name-wrap {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    min-width: 0;
  }

  .name-wrap .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: var(--radius-round);
  }

  .badge-soft {
    flex: none;
    padding: 0 var(--space-xxs);
    border-radius: var(--radius-sm);
    background: var(--color-hover);
    color: var(--text-color-secondary);
    font-size: var(--font-size-xxs);
    font-weight: var(--font-weight-regular);
  }

  .is-archived .name {
    color: var(--text-color-secondary);
  }

  .edit-wrap {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  .color-picker {
    flex: none;
    width: 34px;
    height: 28px;
    padding: 1px;
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-md);
    background: var(--color-page);
    cursor: pointer;
  }

  .edit-name {
    width: min(16rem, 40vw);
    height: 28px;
    padding: 0 var(--space-xs);
    border-radius: var(--radius-md);
  }

  .row-actions {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-xxs);
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--color-primary);
    font: inherit;
    font-size: var(--font-size-xs);
    cursor: pointer;
  }

  .link.cancel {
    color: var(--text-color-secondary);
  }

  .link:disabled {
    color: var(--text-color-disabled);
    cursor: default;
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

  .remark-cell {
    max-width: 22rem;
    text-align: left;
  }

  .fallback-row {
    color: var(--text-color-secondary);
  }

  .readonly {
    color: var(--text-color-placeholder);
  }
</style>
