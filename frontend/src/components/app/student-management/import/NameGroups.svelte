<script lang="ts">
  import type {NameConflict} from "$types";
  import {CaretRightIcon} from "phosphor-svelte";
  import {untrack} from "svelte";

  let {
    conflicts,
    chosen,
    disabled,
    onAdopt,
  }: {
    conflicts: NameConflict[];
    /** 学号 -> 已采纳的姓名；后端不再要求裁决的组也还在这里，用来显示「已选」 */
    chosen: Record<string, string>;
    disabled: boolean;
    onAdopt: (studentNo: string, name: string) => void;
  } = $props();

  /**
   * 所有出现过的分组：后端裁决完一组就不再把它放进 name_conflicts，
   * 只留待裁决的话，选完就整组消失，用户想改也找不回来
   */
  let archive = $state<Record<string, NameConflict>>(
    untrack(() => Object.fromEntries(conflicts.map((conflict) => [conflict.student_no, conflict]))),
  );
  /** 折叠状态按学号记：重算会换掉整个 NameConflict 数组，展开/收起不该跟着丢 */
  let collapsed = $state<Record<string, boolean>>({});
  /** 点下去到清单回来之间先亮起选中的那个，别让这一下点得没有反应 */
  let picked = $state<Record<string, string>>({});

  let previousUnresolved: string[] = [];

  $effect(() => {
    for (const conflict of conflicts) archive[conflict.student_no] = conflict;
  });

  // 刚被解决的那一组自动折起来；已经折过的不再折腾
  $effect(() => {
    const now = conflicts.map((conflict) => conflict.student_no);
    for (const studentNo of previousUnresolved) {
      if (!now.includes(studentNo)) collapsed[studentNo] = true;
    }
    previousUnresolved = now;
  });

  let single = $derived(Object.keys(archive).length === 1);

  /** 按组内首行排序，和文件里的顺序一致 */
  let groups = $derived(
    Object.values(archive).sort(
      (a, b) =>
        Math.min(...a.candidates.map((candidate) => candidate.row_nos[0] ?? 0)) -
        Math.min(...b.candidates.map((candidate) => candidate.row_nos[0] ?? 0)),
    ),
  );

  /** 选中的姓名：本地这一次点击优先，其次才是回传过的选择 */
  function selectedName(studentNo: string): string | undefined {
    return picked[studentNo] ?? chosen[studentNo];
  }

  function choose(studentNo: string, name: string) {
    if (selectedName(studentNo) === name) return;
    picked[studentNo] = name;
    onAdopt(studentNo, name);
  }
</script>

<div class="groups">
  {#each groups as conflict (conflict.student_no)}
    {@const open = single || !collapsed[conflict.student_no]}
    {@const selected = selectedName(conflict.student_no)}
    <section class="group">
      {#if single}
        <div class="group-head single">
          <span class="group-no">{conflict.student_no}</span>
          <span class="status" class:done={selected}>{selected ? `已选「${selected}」` : "未选择"}</span>
        </div>
      {:else}
        <button
          type="button"
          class="group-head"
          aria-expanded={open}
          onclick={() => (collapsed[conflict.student_no] = open)}
        >
          <span class="caret" class:open><CaretRightIcon size={12} /></span>
          <span class="group-no">{conflict.student_no}</span>
          <span class="status" class:done={selected}>{selected ? `已选「${selected}」` : "未选择"}</span>
        </button>
      {/if}

      {#if open}
        <div class="group-body">
          <div class="names">
            {#each conflict.candidates as candidate (candidate.name)}
              <button
                type="button"
                class="name"
                class:selected={selected === candidate.name}
                aria-pressed={selected === candidate.name}
                {disabled}
                onclick={() => choose(conflict.student_no, candidate.name)}
              >
                <span class="name-text">{candidate.name}</span>
                <span class="name-rows">第 {candidate.row_nos.join("、")} 行</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </section>
  {/each}
</div>

<style>
  .groups {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }

  .group {
    padding-bottom: var(--space-xs);
    border-top: var(--border-size-xxs) solid var(--border-color-3);
  }

  .group:first-child {
    border-top: none;
  }

  .group-head {
    width: 100%;
    min-height: var(--size-md);
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-xxs);
    border: none;
    background: transparent;
    color: var(--text-color-primary);
    font-family: inherit;
    font-size: var(--font-size-sm);
    text-align: left;
    cursor: pointer;
  }

  .group-head:hover:not(.single) {
    background: var(--color-hover);
  }

  .group-head.single {
    padding-left: 0;
    cursor: default;
  }

  .caret {
    display: inline-flex;
    flex: none;
    color: var(--text-color-secondary);
    transition: transform var(--transition-duration-fast) var(--transition-ease);
  }

  .caret.open {
    transform: rotate(90deg);
  }

  .group-no {
    font-weight: var(--font-weight-bold);
    font-variant-numeric: tabular-nums;
  }

  /* 折起来以后，这一行仍要说明「这一组现在是什么状态」 */
  .status {
    margin-left: auto;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
    white-space: nowrap;
  }

  .status.done {
    color: var(--color-success);
    font-weight: var(--font-weight-bold);
  }

  .group-body {
    padding: var(--space-xxs) var(--space-xxs) var(--space-xs) var(--space-md);
  }

  .names {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-xs);
  }

  /* 平常无色，点下去变蓝：这一下就是「交给后端的那个姓名」 */
  .name {
    min-height: var(--size-md);
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-sm);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-color-primary);
    font-family: inherit;
    font-size: var(--font-size-sm);
    cursor: pointer;
    transition:
      border-color var(--transition-duration-fast) var(--transition-ease),
      background-color var(--transition-duration-fast) var(--transition-ease);
  }

  .name:hover:not(:disabled):not(.selected) {
    border-color: var(--border-color-5);
    background: var(--color-hover);
  }

  .name.selected {
    border-color: var(--color-primary);
    background: var(--color-primary);
    color: var(--color-page);
    font-weight: var(--font-weight-bold);
  }

  .name:disabled {
    cursor: not-allowed;
    opacity: var(--opacity-disabled);
  }

  .name-rows {
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-regular);
    color: var(--text-color-secondary);
  }

  .name.selected .name-rows {
    color: color-mix(in srgb, var(--color-page) 80%, transparent);
  }
</style>
