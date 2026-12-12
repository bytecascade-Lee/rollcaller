<script lang="ts">
  import AttendanceStatusBadge from "$components/app/record-history/AttendanceStatusBadge.svelte";
  import {AttendanceStatusCommand} from "$commands";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {DateTimeUtils} from "$utils";

  let {onclose}: {onclose: () => void} = $props();

  let selected = $state<Set<number>>(new Set());
  let busy = $state(false);
  let restoredCount = $state(0);

  const rows = $derived(attendanceStatusStore.deleted);
  const liveSelected = $derived.by(() => {
    const existing = new Set(rows.map((row) => Number(row.id)));
    return new Set([...selected].filter((id) => existing.has(id)));
  });
  const allSelected = $derived(rows.length > 0 && liveSelected.size === rows.length);
  const restoreLabel = $derived(
    busy ? "处理中..." : liveSelected.size > 0 ? `恢复选中（${liveSelected.size}）` : "恢复选中",
  );

  function toggle(id: number) {
    const next = new Set(selected);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    selected = next;
    restoredCount = 0;
  }

  function selectAll() {
    if (allSelected) {
      const next = new Set(selected);
      for (const row of rows) next.delete(Number(row.id));
      selected = next;
    } else {
      selected = new Set([...selected, ...rows.map((row) => Number(row.id))]);
    }
    restoredCount = 0;
  }

  async function restoreSelected() {
    if (busy || liveSelected.size === 0) return;
    const ids = [...liveSelected];
    busy = true;
    try {
      for (const id of ids) await AttendanceStatusCommand.restore(id);
      await attendanceStatusStore.load();
      selected = new Set();
      restoredCount = ids.length;
    } catch (e) {
      messageStore.show(e);
    } finally {
      busy = false;
    }
  }

  function close() {
    if (!busy) onclose();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="overlay" onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="dialog wide" onclick={(e) => e.stopPropagation()}>
    <h3 class="title">恢复已删除出勤状态</h3>
    <p class="subtitle">恢复后，这个状态会重新出现在点名页与历史记录页的候选里。</p>

    <div class="table">
      <table>
        <thead>
          <tr>
            <th class="select-cell">
              {#if rows.length > 0}
                <input checked={allSelected} onchange={selectAll} type="checkbox" />
              {/if}
            </th>
            <th>状态</th>
            <th>删除时间</th>
          </tr>
        </thead>
        <tbody>
          {#if rows.length === 0}
            <tr>
              <td class="empty" colspan={3}>没有已删除的出勤状态</td>
            </tr>
          {:else}
            {#each rows as row (row.id)}
              {@const id = Number(row.id)}
              <tr>
                <td class="select-cell">
                  <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                </td>
                <td><AttendanceStatusBadge {id} /></td>
                <td>{row.deleted_at ? DateTimeUtils.format(row.deleted_at) : "—"}</td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>

    {#if restoredCount > 0}
      <p class="restored">已恢复 {restoredCount} 个出勤状态。</p>
    {/if}

    <div class="button-group">
      <button class="button" disabled={busy} onclick={close} type="button">取消</button>
      {#if rows.length > 0}
        <button class="button yes" disabled={liveSelected.size === 0 || busy} onclick={restoreSelected} type="button">
          {restoreLabel}
        </button>
      {/if}
    </div>
  </div>
</div>

<style>
  .dialog.wide {
    height: 80%;
    max-height: 80%;
  }

  .empty {
    padding: var(--space-xxl) 0;
    color: var(--text-color-secondary);
    text-align: center;
  }

  .restored {
    margin: 0;
    color: var(--color-primary);
    font-size: var(--font-size-sm);
  }
</style>
