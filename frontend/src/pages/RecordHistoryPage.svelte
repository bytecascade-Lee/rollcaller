<script lang="ts">
  import {recordStore} from "$stores/recordStore.svelte";
  import {classStore} from "$stores/classStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import ClassChip from "$components/common/ClassChip.svelte";
  import {DateTimeUtils} from "$utils";
  import type {RecordGroupMetaData, RecordOverlayName, RollcallRecord} from "$types";
  import {
    ArrowClockwiseIcon,
    ArrowDownIcon,
    ArrowsDownUpIcon,
    ArrowUpIcon,
    ClockCounterClockwiseIcon,
    FileArrowDownIcon,
    MagnifyingGlassIcon,
    PencilIcon,
    PencilSimpleIcon,
  } from "phosphor-svelte";
  import {recordService} from "$services/RecordService.svelte";
  import AttendanceStatusBadge from "$components/app/record-history/AttendanceStatusBadge.svelte";
  import EditRecord from "$components/app/record-history/EditRecord.svelte";
  import type {EntryRegistry} from "$routing/registry";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import ExportRecords from "$components/app/record-history/ExportRecords.svelte";
  import {appNavigate} from "$routing/app/navigate";

  let selected = $state<Set<bigint>>(new Set());
  let {
    active = $bindable(false),
    overlays,
  }: {
    active?: boolean;
    /** 本页可见的落点表（类型收窄到本页子树） */
    overlays: EntryRegistry<RecordOverlayName, AppEntryPayload>;
  } = $props();
  let sortKey = $state("");
  let isAsc = $state(true);
  let searchQuery = $state("");

  let display = $derived<RollcallRecord[]>(
    [...recordStore.records]
      .filter((record) => scopeStore.matchesClass(record.class_id))
      .filter((record) => {
        return (
          record.student_no.toLowerCase().includes(searchQuery) ||
          record.name.toLowerCase().includes(searchQuery) ||
          record.remark?.toLowerCase().includes(searchQuery) ||
          DateTimeUtils.format(record.rollcall_at).toLowerCase().includes(searchQuery)
        );
      })
      .sort((a, b) => {
        if (!sortKey) return 0;
        const key = sortKey as "name" | "student_no" | "attendance_status" | "remark" | "rollcall_at";
        const valA = a[key];
        const valB = b[key];
        let cmp: number;
        if (key === "rollcall_at") {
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

  function sort(key: string) {
    if (sortKey === key) {
      isAsc = !isAsc;
    } else {
      sortKey = key;
      // 如果是按照点名时间排序，则先倒序
      // 其他的则是正常情况，正序
      isAsc = sortKey != "rollcall_at";
    }
  }

  let groupInfo = $derived<RecordGroupMetaData[]>(recordService.group(display));

  /** 生效的选择集：按"记录仍然存在"过滤（与学生管理页同一套语义） */
  let liveSelected = $derived.by(() => {
    const existing = new Set(recordStore.records.map((record) => record.id));
    return new Set([...selected].filter((id) => existing.has(id)));
  });

  let displaySelectedCount = $derived(display.filter((r) => liveSelected.has(r.id)).length);

  /** 勾选集 → 载荷。载荷只装 id，行由弹窗按 id 从 store 实时取 */
  let selectedIds = $derived([...liveSelected].map(Number));

  export function select(id: bigint) {
    if (selected.has(id)) {
      let set = new Set(selected);
      set.delete(id);
      selected = set;
    } else {
      selected = new Set([...selected, id]);
    }
  }

  /** 子组件回报新的选择集：选中集归本页所有，弹窗不直接改它 */
  export function setSelection(ids: readonly bigint[]) {
    selected = new Set(ids);
  }

  /** 表头全选：只作用于当前可见的行，且不丢掉看不见的选中项 */
  export function selectAll() {
    if (display.length > 0 && displaySelectedCount === display.length) {
      const rest = new Set(selected);
      for (const record of display) rest.delete(record.id);
      selected = rest;
    } else {
      selected = new Set([...selected, ...display.map((record) => record.id)]);
    }
  }

  function goRollcall() {
    appNavigate.enter(AppEntry.rollcall);
  }
</script>

<!-- 页面根节点由 .content > * 提供布局与激活态 -->
<div class:active>
  <div class="toolbar">
    <div class="icon-button-group">
      <button
        aria-label="批量修改记录"
        class="icon-button"
        data-anchor={AppEntry.editRecord}
        disabled={selectedIds.length == 0}
        onclick={() => appNavigate.enter(AppEntry.editRecord, selectedIds)}
        title="批量修改记录"
      >
        <PencilIcon size="24" />
      </button>
      <button
        aria-label="导出记录"
        class="icon-button"
        data-anchor={AppEntry.exportRecord}
        disabled={recordStore.isLoading}
        onclick={() =>
          appNavigate.enter(AppEntry.exportRecord, {
            filtered: display.map((record) => Number(record.id)),
            selected: selectedIds,
          })}
        title="导出记录"
      >
        <FileArrowDownIcon size="24" />
      </button>
      <span aria-hidden="true" class="divider"></span>
      <button
        aria-label="刷新"
        class="icon-button"
        disabled={recordStore.isLoading}
        onclick={() => recordStore.load()}
        title="刷新"
      >
        <ArrowClockwiseIcon size="24" />
      </button>
    </div>
    <div class="search">
      <MagnifyingGlassIcon size="18" />
      <input
        bind:value={searchQuery}
        disabled={recordStore.isLoading}
        placeholder="搜索学号、姓名或备注"
        type="search"
      />
    </div>
  </div>

  <p class="scope-note">
    记录里的班级是点名那一刻的班级；转班不改写历史。{scopeStore.hasTags ? "标签只作用于点名。" : ""}
  </p>

  <div class="table">
    <table>
      <thead>
        <tr>
          <th style:border="0px" style:width="8px"></th>
          <th>
            <input
              type="checkbox"
              checked={display.length > 0 && displaySelectedCount == display.length}
              indeterminate={displaySelectedCount > 0 && displaySelectedCount < display.length}
              onchange={selectAll}
              style:visibility={recordStore.records.length > 0 ? "visible" : "hidden"}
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
          <th class="sortable" onclick={() => sort("attendance_status")}>
            <PencilSimpleIcon size="14" weight="bold" />
            状态
            {#if sortKey === "attendance_status"}
              {#if isAsc}
                <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
              {:else}
                <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
              {/if}
            {:else}
              <ArrowsDownUpIcon size="14" />
            {/if}
          </th>
          <th class="sortable" onclick={() => sort("remark")}>
            <PencilSimpleIcon size="14" weight="bold" />
            备注
            {#if sortKey === "remark"}
              {#if isAsc}
                <ArrowUpIcon size="14" weight="bold" color="var(--color-primary)" />
              {:else}
                <ArrowDownIcon size="14" weight="bold" color="var(--color-primary)" />
              {/if}
            {:else}
              <ArrowsDownUpIcon size="14" />
            {/if}
          </th>
          <th class="sortable" onclick={() => sort("rollcall_at")}>
            点名时间
            {#if sortKey === "rollcall_at"}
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
        {#if recordStore.isLoading && !recordStore.loadedOnce}
          {#each Array(5) as _, i (i)}
            <tr class="placeholder"><td colspan={9}></td></tr>
          {/each}
        {:else if display.length == 0}
          <tr>
            <td class="empty" colspan={9}>
              {#if searchQuery && recordStore.records.length > 0}
                <MagnifyingGlassIcon size="28" weight="duotone" />
                <p class="title">没有匹配「{searchQuery}」的记录</p>
                <p class="detail">换个学号、姓名或备注再试一试</p>
              {:else if scopeStore.isActive && recordStore.records.length > 0}
                <ClockCounterClockwiseIcon size="28" weight="duotone" />
                <p class="title">当前范围下没有记录</p>
                <p class="detail">左下角可以调整班级范围；标签不筛历史。</p>
              {:else}
                <ClockCounterClockwiseIcon size="28" weight="duotone" />
                <p class="title">还没有历史记录</p>
                <p class="detail">每次点名都会在这里留下一条记录</p>
                <div class="button-group">
                  <button class="button yes" onclick={goRollcall}>去点名</button>
                </div>
              {/if}
            </td>
          </tr>
        {:else}
          {#each display as record, index (record.id)}
            {@const color = recordService.groupColors[groupInfo[index].groupIndex % recordService.groupColors.length]}
            <tr>
              {#if groupInfo[index].isStart}
                <!-- 当按照点名时间排序，或按照默认排序（等于空字符串时），显示分组信息 -->
                <!-- 否则隐藏分组信息 -->
                <!-- 至于使用 visibility 而非 display='none'，是防止表结构来回变动，干扰视觉 -->
                <td
                  rowspan={groupInfo[index].rowspan}
                  style:background={color}
                  style:border-bottom="0px"
                  style:visibility={sortKey == "rollcall_at" || sortKey == "" ? "visible" : "hidden"}
                ></td>
              {/if}
              <td><input type="checkbox" checked={selected.has(record.id)} onchange={() => select(record.id)} /></td>
              <td>{index + 1}</td>
              <td>{record.name}</td>
              <td>{record.student_no}</td>
              <td class="cell-class">
                <ClassChip color={classStore.color(record.class_id)} name={classStore.name(record.class_id)} />
              </td>
              <td
                class="cell-status"
                class:is-changed={recordService.lastChangedId === record.id}
                onclick={() => recordService.updateToNextStatus(record.id, record.attendance_status)}
              >
                <AttendanceStatusBadge id={record.attendance_status} />
              </td>
              <td><div class="clamp-2">{record.remark ?? ""}</div></td>
              <td>{DateTimeUtils.format(record.rollcall_at)}</td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>
</div>

<EditRecord onselect={setSelection} {overlays} />
<ExportRecords {overlays} />

<style>
  .scope-note {
    margin: 0;
    color: var(--on-surface-subtle);
    font-size: var(--font-size-xs);
  }

  .cell-class {
    max-width: 6rem;
  }

  .cell-class :global(.class-chip) {
    max-width: 5.5rem;
  }
</style>
