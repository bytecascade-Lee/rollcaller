<script lang="ts">
  import ClassIcon from "$components/common/ClassIcon.svelte";
  import {ClassCommand} from "$commands";
  import {classStore} from "$stores/classStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import {DateTimeUtils} from "$utils";

  let {onclose}: {onclose: () => void} = $props();

  let selected = $state<Set<number>>(new Set());
  let busy = $state(false);
  let restoredCount = $state(0);

  const rows = $derived(classStore.archived);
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
      for (const id of ids) await ClassCommand.restore(id);
      await classStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
      selected = new Set();
      restoredCount = ids.length;
    } catch (e) {
      // 逐条调用，失败前可能已经恢复了一部分；重新拉取，避免弹窗继续展示旧状态
      await classStore.load();
      scopeStore.ensureValid(classStore.classes, tagStore.tags);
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
    <h3 class="title">恢复已归档班级</h3>
    <p class="subtitle">
      恢复后，班级会重新出现在班级列表与学生选择器中。若已有同名活跃班级，需要先改名或归档现有班级。
    </p>

    <div class="table">
      <table>
        <thead>
          <tr>
            <th class="select-cell">
              {#if rows.length > 0}
                <input checked={allSelected} onchange={selectAll} type="checkbox" />
              {/if}
            </th>
            <th>班级</th>
            <th>创建时间</th>
          </tr>
        </thead>
        <tbody>
          {#if rows.length === 0}
            <tr>
              <td class="empty" colspan={3}>没有已归档的班级</td>
            </tr>
          {:else}
            {#each rows as row (row.id)}
              {@const id = Number(row.id)}
              <tr>
                <td class="select-cell">
                  <input checked={liveSelected.has(id)} onchange={() => toggle(id)} type="checkbox" />
                </td>
                <td class="name-cell">
                  <span class="name-wrap">
                    <ClassIcon
                      color={row.color}
                      fontSize={13}
                      name={classStore.displayName(row)}
                      radius={6}
                      size={22}
                    />
                    <span class="name" title={classStore.displayName(row)}>{classStore.displayName(row)}</span>
                  </span>
                </td>
                <td>{DateTimeUtils.format(row.created_at)}</td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
    </div>

    {#if restoredCount > 0}
      <p class="restored">已恢复 {restoredCount} 个班级。</p>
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

  .name-cell {
    text-align: left;
  }

  .name-wrap {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    min-width: 0;
  }

  .name {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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
