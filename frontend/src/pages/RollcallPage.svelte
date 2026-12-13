<script lang="ts">
  import {onDestroy} from "svelte";
  import {rollcallEngine} from "$services/RollcallEngine.svelte";
  import type {RecordGroupMetaData, RollcallRecord} from "$types";
  import {DateTimeUtils} from "$utils";
  import {recordService} from "$services/RecordService.svelte";
  import AttendanceStatusBadge from "$components/app/record-history/AttendanceStatusBadge.svelte";
  import {
    ArrowDownIcon,
    ArrowsDownUpIcon,
    ArrowUpIcon,
    DiceFourIcon,
    MinusIcon,
    PlusIcon,
    UsersIcon,
  } from "phosphor-svelte";
  import RollcallSettings from "$components/app/rollcall/RollcallSettings.svelte";
  import {recordStore, rosterStore, scopeStore, studentStore} from "$stores";
  import {destroyScheduler, initScheduler} from "$services/TtsScheduler.svelte.js";
  import {appNavigate} from "$routing/app/navigate";
  import {AppEntry} from "$routing/app/entries.generated";

  const engine = rollcallEngine;
  let {active = $bindable(false)} = $props();
  let sortKey = $state("rollcall_at");
  let isAsc = $state(true);
  let tableEl = $state<HTMLDivElement | null>(null);
  let display = $derived<RollcallRecord[]>(
    [...recordStore.records]
      .filter((r) => r.id > recordStore.boundaryPoint)
      .sort((a, b) => {
        if (!sortKey) return 0;
        const key = sortKey as "name" | "student_no" | "attendance_status" | "remark" | "rollcall_at";
        const valA = key === "attendance_status" ? Number(a[key]) : a[key];
        const valB = key === "attendance_status" ? Number(b[key]) : b[key];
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
  let groupInfo = $derived<RecordGroupMetaData[]>(recordService.group(display));

  function sort(key: string) {
    if (sortKey === key) {
      isAsc = !isAsc;
    } else {
      sortKey = key;
      isAsc = true;
    }
  }

  function startStudentManagement() {
    appNavigate.enter(AppEntry.studentManagement);
  }

  /** 次数加减：短按一步，长按 320ms 后每 70ms 连续调整 */
  let holdTimer: ReturnType<typeof setTimeout> | undefined;
  let holdInterval: ReturnType<typeof setInterval> | undefined;
  let holding = false;
  let holdFired = false;

  function maxTimes() {
    return Math.max(1, rosterStore.count);
  }

  function stepTimes(delta: number) {
    if (engine.isRolling) return;
    const next = Math.min(maxTimes(), Math.max(1, engine.totalTimes + delta));
    if (next === engine.totalTimes) {
      stopHold();
      return;
    }
    engine.updateTotalTimes(next);
  }

  function startHold(delta: number) {
    if (engine.isRolling) return;
    stopHold();
    holding = true;
    holdFired = false;
    holdTimer = setTimeout(() => {
      holdTimer = undefined;
      if (!holding) return;
      holdFired = true;
      stepTimes(delta);
      if (holding) {
        holdInterval = setInterval(() => stepTimes(delta), 70);
      }
    }, 320);
  }

  function stopHold() {
    holding = false;
    if (holdTimer !== undefined) clearTimeout(holdTimer);
    if (holdInterval !== undefined) clearInterval(holdInterval);
    holdTimer = undefined;
    holdInterval = undefined;
  }

  /** 指针离开/取消：不会再有 click，顺带清掉长按标记 */
  function cancelHold() {
    stopHold();
    holdFired = false;
  }

  function clickTimes(delta: number) {
    // 长按结束时浏览器仍会补一个 click，这里吃掉它
    if (holdFired) {
      holdFired = false;
      return;
    }
    stepTimes(delta);
  }

  onDestroy(stopHold);

  // 名册由后端给：激活本页或切换范围时重拉
  $effect(() => {
    if (!active) return;
    void scopeStore.classIds;
    void scopeStore.tagIds;
    void rosterStore.load();
  });

  // 范围收窄后，已设定的点名次数不能超过候选人数
  $effect(() => {
    const max = Math.max(1, rosterStore.count);
    if (engine.totalTimes > max) engine.updateTotalTimes(max);
  });

  // 表格按点名时间升序排列，新点名记录追加在最后一行。
  // 记录条数变化（新增/首次加载）时，将滚动容器自动滚到底部以显示最新记录。
  $effect(() => {
    // 读一次长度即可建立依赖；`void` 是为了让"有意只读不消费"这件事对 linter 显式
    void display.length;
    if (tableEl && sortKey == "rollcall_at" && isAsc) {
      tableEl.scrollTop = tableEl.scrollHeight;
    }
  });

  // TTS 调度器生命周期
  $effect(() => {
    initScheduler();
    return () => destroyScheduler();
  });
</script>

<div class:active>
  <section class="result">
    {#if engine.currentName}
      <span class="name displaying">{engine.currentName}</span>
    {:else if rosterStore.loadedOnce && rosterStore.count === 0 && !studentStore.isLoading}
      <span class="name waiting">暂无学生</span>
    {:else}
      <span class="name waiting">等待点名</span>
    {/if}
  </section>

  <div class="toolbar">
    <div class="field">
      <span class="field-label">总人数</span>
      <span class="stat-value">{rosterStore.count}</span>
    </div>

    <div class="field">
      <span class="field-label">已完成</span>
      <span class="stat-value">{engine.completedTimes}/{engine.totalTimes}</span>
    </div>

    <div class="field stacked">
      <span class="field-label">次数</span>
      <div class="times-control">
        <button
          aria-label="减少次数（长按快速减少）"
          class="icon-button"
          disabled={engine.isRolling || engine.totalTimes <= 1}
          onblur={cancelHold}
          onclick={() => clickTimes(-1)}
          oncontextmenu={(e) => e.preventDefault()}
          onpointercancel={cancelHold}
          onpointerdown={(e) => {
            if (e.button === 0) startHold(-1);
          }}
          onpointerleave={cancelHold}
          onpointerup={stopHold}
          title="减少次数（长按快速减少）"
          type="button"
        >
          <MinusIcon size="18"/>
        </button>
        <input
          type="text"
          inputmode="none"
          value={engine.totalTimes}
          disabled={engine.isRolling}
          oninput={(e) => {
            const raw = e.currentTarget.value;
            const cleaned = raw.replace(/[^0-9]/g, "");
            if (cleaned === "") {
              // 如果清空了，设为最小值
              e.currentTarget.value = "1";
              return;
            }
            let val = Number(cleaned);
            const max = rosterStore.count || 1;
            if (val < 1) val = 1;
            if (val > max) val = max;
            e.currentTarget.value = String(val);
            engine.updateTotalTimes(val);
          }}
          onblur={(e) => {
            // 失焦时最终校验
            const val = Number(e.currentTarget.value);
            const max = rosterStore.count || 1;
            let finalVal = val;
            if (isNaN(finalVal) || finalVal < 1) finalVal = 1;
            if (finalVal > max) finalVal = max;
            e.currentTarget.value = String(finalVal);
            engine.updateTotalTimes(finalVal);
          }}
          onkeydown={(e) => {
            if (
              !/^[0-9]$/.test(e.key) &&
              e.key !== "Backspace" &&
              e.key !== "Delete" &&
              e.key !== "ArrowLeft" &&
              e.key !== "ArrowRight" &&
              e.key !== "Home" &&
              e.key !== "End" &&
              e.key !== "Tab"
            ) {
              e.preventDefault();
            }
          }}
        />
        <button
          aria-label="增加次数（长按快速增加）"
          class="icon-button"
          disabled={engine.isRolling || engine.totalTimes >= (rosterStore.count || 1)}
          onblur={cancelHold}
          onclick={() => clickTimes(1)}
          oncontextmenu={(e) => e.preventDefault()}
          onpointercancel={cancelHold}
          onpointerdown={(e) => {
            if (e.button === 0) startHold(1);
          }}
          onpointerleave={cancelHold}
          onpointerup={stopHold}
          title="增加次数（长按快速增加）"
          type="button"
        >
          <PlusIcon size="18"/>
        </button>
      </div>
    </div>

    <div class="field">
      <span class="field-label">设置</span>
      <RollcallSettings />
    </div>

    <div class="field">
      {#if engine.isRolling}
        <button class="button warn rollcall-button" onclick={() => void engine.toggle()}> 停止点名 </button>
      {:else}
        <button
          class="button yes rollcall-button"
          disabled={rosterStore.count === 0}
          onclick={() => void engine.toggle()}
        >
          开始点名
        </button>
      {/if}
    </div>
  </div>

  <section class="table-section">
    <h3 class="text-title">当前点名记录（{display.length}）</h3>
    <div class="table" bind:this={tableEl}>
      <table>
        <thead>
          <tr>
            <th style:border="0px" style:width="8px"></th>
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
            <th class="sortable" onclick={() => sort("attendance_status")}>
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
              <tr class="placeholder"><td colspan={7}></td></tr>
            {/each}
          {:else if display.length == 0}
            <tr>
              <td class="empty" colspan={7}>
                {#if studentStore.students.length === 0 && !studentStore.isLoading}
                  <UsersIcon size="28" weight="duotone" />
                  <p class="title">还没有学生</p>
                  <p class="detail">转到「学生管理」添加学生，然后开始点名</p>
                  <div class="button-group">
                    <button class="button yes" onclick={startStudentManagement}>学生管理</button>
                  </div>
                {:else if rosterStore.loadedOnce && rosterStore.count === 0 && !studentStore.isLoading && studentStore.students.length > 0}
                  <UsersIcon size="28" weight="duotone" />
                  <p class="title">当前范围下没有可点的学生</p>
                  <p class="detail">左下角可以调整班级与标签范围</p>
                {:else}
                  <DiceFourIcon size="28" weight="duotone" />
                  <p class="title">还没有点名记录</p>
                  <p class="detail">点击上方的「开始点名」，第一条记录会出现在这里</p>
                {/if}
              </td>
            </tr>
          {:else}
            {#each display as record, index (record.id)}
              {@const color = recordService.groupColors[groupInfo[index].groupIndex % recordService.groupColors.length]}
              <tr>
                {#if groupInfo[index].isStart}
                  <td
                    rowspan={groupInfo[index].rowspan}
                    style:background-color={color}
                    style:border="0px"
                    style:visibility={sortKey == "rollcall_at" ? "visible" : "hidden"}
                  ></td>
                {/if}
                <td>{index + 1}</td>
                <td>{record.name}</td>
                <td>{record.student_no}</td>
                <td
                  class="cell-status"
                  class:is-changed={recordService.lastChangedId === record.id}
                  onclick={() => recordService.updateToNextStatus(record.id, Number(record.attendance_status))}
                >
                  <AttendanceStatusBadge id={Number(record.attendance_status)} />
                </td>
                <td><div class="clamp-2">{record.remark ?? ""}</div></td>
                <td>{DateTimeUtils.format(record.rollcall_at)}</td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>
  </section>
</div>

<style>
  .result {
    min-height: 220px;
    display: flex;
    flex-direction: column;
    flex: 1 1 42%;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    padding: var(--space-xxs);
    border-radius: var(--radius-md);
    background: var(--color-page);
  }

  .result .name {
    font-size: clamp(80px, min(15vh, 10vw), 200px);
    font-weight: var(--font-weight-heavy);
    line-height: 1.02;
    white-space: normal;
    max-height: 2.04em;
    overflow: hidden;
    text-wrap: balance;
  }

  .result .name.waiting {
    color: var(--text-color-secondary);
    font-size: clamp(40px, min(8vh, 6vw), 96px);
  }

  .result .name.displaying {
    color: var(--color-primary);
  }

  .stat-value {
    height: 28px;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: var(--font-size-xl);
    font-weight: var(--font-weight-bold);
    color: var(--text-color-content);
    line-height: var(--font-lineheight-1);
  }

  .table-section {
    flex: 1 1 58%;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  /* 空态多了「学生管理」按钮后，全局空态留白（上下各 --space-xl = 28px）已把表格撑出纵向滚动条。
     本页表格高度被姓名区压到 58% 的份额里，只有这里需要收紧；
     `.table-section` 自带作用域哈希，特异性高于 table.css 里的 `.table .empty`。 */
  .table-section :global(.table .empty) {
    padding: var(--space-xs) 0;
  }

  .table-section :global(.table .empty .button-group) {
    padding-top: var(--space-xs);
  }

  .field {
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .field .field-label {
    height: 22px;
    display: flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
  }

  .field input {
    flex: none;
    height: 28px;
    width: 48px;
    box-sizing: border-box;
  }

  .times-control {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .rollcall-button {
    width: 96px;
    /* 横跨标签行(22px) + 间距(--space-xs) + 内容行(28px)，与其它区域等高且更醒目 */
    height: calc(22px + var(--space-xs) + 28px);
    box-sizing: border-box;
    font-size: var(--font-size-lg);
    margin-left: 0;
  }
</style>
