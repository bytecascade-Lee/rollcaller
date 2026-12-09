<script lang="ts">
  import {clickOutside} from "$actions";
  import {HelpRoute} from "$routing/help/entries.generated";
  import {nav} from "$routing/nav";
  import {InfoIcon, ListBulletsIcon, QuestionIcon} from "phosphor-svelte";

  let {onabout}: {onabout: () => void} = $props();

  let open = $state(false);
  /** 触发按钮兼作 clickOutside 的排除项：否则点它会被判成「外部」，先关再被自己打开 */
  let trigger = $state<HTMLButtonElement | null>(null);

  function toggle() {
    open = !open;
  }

  function close() {
    open = false;
  }

  /** 帮助文档仍在另一个窗口：地址是唯一的打开方式，与替换前一致 */
  function goHelp() {
    close();
    nav.go({route: HelpRoute.overview});
  }

  function goAbout() {
    close();
    onabout();
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape" && open) close();
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="entry">
  <button
    aria-expanded={open}
    aria-haspopup="menu"
    aria-label="更多"
    bind:this={trigger}
    class="nav-icon action"
    onclick={toggle}
    title="更多"
  >
    <ListBulletsIcon size="24" />
  </button>

  {#if open}
    <div class="menu" role="menu" use:clickOutside={{callback: close, exclude: trigger ?? undefined}}>
      <button class="menu-item" onclick={goHelp} role="menuitem" type="button">
        <QuestionIcon size="18" />
        <span>帮助文档</span>
      </button>
      <button class="menu-item" onclick={goAbout} role="menuitem" type="button">
        <InfoIcon size="18" />
        <span>关于</span>
      </button>
    </div>
  {/if}
</div>

<style>
  .entry {
    position: relative;
  }

  .menu {
    position: absolute;
    bottom: 0;
    left: calc(100% + var(--space-xs));
    display: flex;
    flex-direction: column;
    gap: var(--space-xxs);
    min-width: 11rem;
    padding: var(--space-xxs);
    border-radius: var(--radius-md);
    background: var(--color-page);
    box-shadow: var(--shadow-md);
    z-index: var(--layer-dropdown);
  }

  .menu-item {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-sm);
    border: none;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-color-content);
    font-family: var(--font-family-sans);
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--transition-duration-fast) var(--transition-ease-in),
      color var(--transition-duration-fast) var(--transition-ease-in);
  }

  .menu-item:hover {
    background: var(--color-hover);
    color: var(--color-primary);
  }
</style>
