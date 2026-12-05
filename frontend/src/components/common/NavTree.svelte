<script lang="ts">
  import type {NavItem, TreeNode} from "$types";
  import {NavTreeUtils} from "$utils";
  import {CaretDownIcon, CaretRightIcon} from "phosphor-svelte";

  let {
    nodes,
    order,
    onselect,
    activeId = $bindable(null),
    jumpToken = 0,
    defaultExpanded = [],
  }: {
    nodes: Record<string, TreeNode>;
    order: Record<string, string[]>;
    onselect?: (id: string) => void;
    activeId?: string | null;
    jumpToken?: number;
    defaultExpanded?: string[];
  } = $props();

  const navTree = $derived(NavTreeUtils.buildNavTree(nodes, order));
  let expandedIds = $derived<Set<string>>(new Set(defaultExpanded));

  function toggleExpand(id: string) {
    const next = new Set(expandedIds);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    expandedIds = next;
  }

  /** 返回从根到目标节点的祖先链（不含目标自身），供选中时自动展开。 */
  function collectAncestors(items: NavItem[], target: string, trail: string[] = []): string[] | null {
    for (const item of items) {
      if (item.id === target) return trail;
      const found = collectAncestors(item.children, target, [...trail, item.id]);
      if (found) return found;
    }
    return null;
  }

  function handleSelect(item: NavItem) {
    activeId = item.id;
    const ancestors = collectAncestors(navTree, item.id);
    if (ancestors && ancestors.length) {
      const next = new Set(expandedIds);
      ancestors.forEach((id) => next.add(id));
      expandedIds = next;
    }
    onselect?.(item.id);
  }

  // 外部跳转（如内部链接）：折叠全部，仅展开到当前 activeId 的路径。
  // 用 lastJumpToken 做守卫，避免用户手动点击树（activeId 变化）触发折叠。
  let lastJumpToken = 0;
  $effect(() => {
    if (jumpToken !== lastJumpToken) {
      lastJumpToken = jumpToken;
      if (jumpToken > 0 && activeId) {
        const ancestors = collectAncestors(navTree, activeId);
        const next = new Set<string>();
        ancestors?.forEach((id) => next.add(id));
        expandedIds = next;
      }
    }
  });

  /**
   * 蓝条挂在选中项内部（见 `.nav-pill`），分支折叠/展开的布局动画会自动带着它一起走，
   * 不需要任何坐标测量、也就不会出现"蓝条停在旧位置"。
   * 只有"换选中条目"时才用 FLIP 把蓝条从旧条目那里滑过来。
   */
  let treeEl = $state<HTMLDivElement | null>(null);
  /** 上一次选中的条目节点；同一个节点上的位置变化不滑动 */
  let lastItem: HTMLElement | null = null;
  let slideTimer = 0;
  let rafId = 0;

  $effect(() => {
    void activeId;
    const item = treeEl?.querySelector<HTMLElement>(".nav-item.is-active") ?? null;
    const pill = item?.querySelector<HTMLElement>(".nav-pill") ?? null;
    if (!item || !pill) {
      lastItem = null;
      return;
    }
    // 旧条目此刻的位置就是蓝条当前所在（折叠还没改布局，它还没来得及动）
    const from = lastItem && lastItem !== item ? lastItem.offsetTop - item.offsetTop : 0;
    lastItem = item;
    if (from === 0) return;

    // FLIP：先无过渡地摆回旧位置并强制回流，下一帧放开过渡，蓝条就滑回 0
    pill.style.transition = "none";
    pill.style.transform = `translateY(${from}px)`;
    void pill.offsetWidth;
    // 蓝条在飞的时候字先压在深色、落地再翻白，否则会出现"白字跑得比蓝条快"
    item.classList.add("is-sliding");
    cancelAnimationFrame(rafId);
    rafId = requestAnimationFrame(() => {
      pill.style.transition = "";
      pill.style.transform = "";
      clearTimeout(slideTimer);
      slideTimer = window.setTimeout(() => item.classList.remove("is-sliding"), 200);
    });
  });
</script>

<div class="tree-nav" bind:this={treeEl}>
  {#each navTree as item (item.id)}
    {@render treeItem(item, 0)}
  {/each}
</div>

{#snippet treeItem(item: NavItem, level: number)}
  {@const hasChildren = item.children.length > 0}
  {@const isExpanded = expandedIds.has(item.id)}
  {@const isActive = activeId === item.id}
  <div class="tree-node">
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="nav-item"
      class:is-active={isActive}
      class:is-leaf={!hasChildren}
      class:is-parent={hasChildren}
      class:is-expanded={isExpanded}
      class:is-root={level == 0}
      style:padding-left={`${level * 8}px`}
      onclick={() => (hasChildren ? toggleExpand(item.id) : handleSelect(item))}
    >
      {#if isActive}
        <span class="nav-pill"></span>
      {/if}

      {#if hasChildren}
        <span class="arrow">
          {#if isExpanded}
            <CaretDownIcon size="12" weight="bold" />
          {:else}
            <CaretRightIcon size="12" weight="bold" />
          {/if}
        </span>
      {:else}
        <span class="arrow-placeholder"></span>
      {/if}

      <span class="title">{item.title}</span>
    </div>

    <!-- 子级始终渲染，靠 grid-template-rows 0fr ↔ 1fr 做折叠动画：
         收缩高度会像布局动画一样把下方节点一起推上去，蓝条挂在节点内部，自然同步 -->
    {#if hasChildren}
      <div class="tree-children" class:is-open={isExpanded}>
        <div class="tree-children-inner">
          {#each item.children as child (child.id)}
            {@render treeItem(child, level + 1)}
          {/each}
        </div>
      </div>
    {/if}
  </div>
{/snippet}

<style>
  .arrow,
  .arrow-placeholder {
    width: 12px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .title {
    flex: 1;
    font-size: var(--font-size-xs);
  }
</style>
