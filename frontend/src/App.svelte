<script lang="ts">
  import "open-props/style";
  import "$styles/animation.css";
  import "$styles/attendance-status-budge.css";
  import "$styles/button.css";
  import "$styles/card.css";
  import "$styles/content.css";
  import "$styles/dialog.css";
  import "$styles/field.css";
  import "$styles/footbar.css";
  import "$styles/global-form-reset.css";
  import "$styles/icon-button.css";
  import "$styles/logo.css";
  import "$styles/nav.css";
  import "$styles/popover.css";
  import "$styles/progress.css";
  import "$styles/search.css";
  import "$styles/sidebar.css";
  import "$styles/state.css";
  import "$styles/switch.css";
  import "$styles/table.css";
  import "$styles/text.css";
  import "$styles/tokens.css";
  import "$styles/toolbar.css";
  import RollcallPage from "$pages/RollcallPage.svelte";
  import RecordHistoryPage from "$pages/RecordHistoryPage.svelte";
  import StudentManagementPage from "$pages/StudentManagementPage.svelte";
  import MetaManagementPage from "$pages/MetaManagementPage.svelte";
  import {BrowserIcon, ClockCounterClockwiseIcon, DiceFourIcon, UsersIcon} from "phosphor-svelte";
  import {NavCommand} from "$commands";
  import {onMount} from "svelte";
  import AboutDialog from "$components/app/AboutDialog.svelte";
  import AppTitleBar from "$components/app/AppTitlebar.svelte";
  import SideMenu from "$components/app/SideMenu.svelte";
  import UpdaterDialog from "$components/app/updater/UpdaterDialog.svelte";
  import MessageDialog from "$components/common/MessageDialog.svelte";
  import {getCurrentWebviewWindow} from "@tauri-apps/api/webviewWindow";
  import {listen} from "@tauri-apps/api/event";
  import {nav} from "$routing/nav";
  import {createEntryRegistry} from "$routing/registry";
  import {appDomain} from "$routing/app/domain.svelte";
  import {APP_ENTRY_PARENT, AppEntry, type AppEntryId, type AppEntryPayload} from "$routing/app/entries.generated";
  import {appNavigate} from "$routing/app/navigate";
  import {updateUiStore} from "$stores/UpdaterStore.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import {leaveGuard} from "$stores/leaveGuard.svelte";
  import {attendanceStatusStore} from "$stores/attendanceStatusStore.svelte";
  import {classStore} from "$stores/classStore.svelte";
  import {recordStore} from "$stores/recordStore.svelte";
  import {scopeStore} from "$stores/scopeStore.svelte";
  import {studentStore} from "$stores/studentStore.svelte";
  import {studentTagStore} from "$stores/studentTagStore.svelte";
  import {tagStore} from "$stores/tagStore.svelte";
  import ScopeButton from "$components/app/ScopeButton.svelte";

  /** 关于面板：只读信息，不占地址，故与更新弹窗同层、本地开关 */
  let aboutOpen = $state(false);
  const window = getCurrentWebviewWindow();

  const overlays = createEntryRegistry<AppEntryId, AppEntryPayload>();
  // 注册表只能由组件创建（它持有组件树），装进域之后"落地"就全在 `appDomain` 里了
  const uninstallLanding = appDomain.install(overlays);
  /** 当前卡片 = 已落地链的链首 */
  const activeCard = $derived(appDomain.chain[0] ?? null);
  /** 蓝块位置：只由当前卡片决定，样式不再按 nth-child 枚举档位 */
  const activeIndex = $derived(
    activeCard === AppEntry.studentManagement
      ? 1
      : activeCard === AppEntry.recordHistory
        ? 2
        : activeCard === AppEntry.metaManagement
          ? 3
          : 0,
  );
  /** 是否有模态弹窗（含需要用户回答的确认框） */
  const modalOpen = $derived(updateUiStore.open || messageStore.isOpen || aboutOpen);

  const uninstallNav = nav.install({
    domain: appDomain,
    forward: (action) => NavCommand.navOpen(action),
  });

  /**
   * 侧边栏切卡片：唯一的闸门。
   *
   * 导入工作区只盖住学生面板，侧边栏就在旁边、随时点得到，所以换卡片前必须先问 `leaveGuard`：
   * 它由当前页内工作区持有，有未落库的进度时会拦下来问一句，回答「留在本页」就什么都不发生。
   * 帮助文档不过这道闸 —— 它在另一个窗口打开，不动本窗口的任何状态
   */
  async function enterCard(entry: AppEntryId) {
    if (!(await leaveGuard.allow())) return;
    appNavigate.enter(entry);
  }

  onMount(() => {
    // 更新：订阅广播 + 恢复现场 + 空闲时自动检查一次
    void updateUiStore.bootstrap();

    let mounted = true;
    // 范围按钮住在 shell 上，任何页都点得到：这些仓库必须在骨架启动时就有数据
    void (async () => {
      await Promise.all([
        studentStore.load(),
        recordStore.load(),
        attendanceStatusStore.load(),
        classStore.load(),
        tagStore.load(),
        studentTagStore.load(),
      ]);
      // 加载失败时数组是空的，别把已保存的范围误判成失效
      if (mounted && classStore.loadedOnce && tagStore.loadedOnce) {
        scopeStore.ensureValid(classStore.classes, tagStore.tags);
      }
    })();

    let disposeNav: (() => void) | null = null;
    let unlisten: (() => void) | null = null;
    let assertTimer: ReturnType<typeof setTimeout> | null = null;

    void (async () => {
      const pending = await NavCommand.navTakePending();
      const initial = pending ? {route: pending.route, payload: pending.payload ?? undefined} : undefined;
      disposeNav = nav.start({route: appNavigate.path(AppEntry.rollcall)}, initial);

      unlisten = await listen(NavCommand.NAV_WAKE_EVENT, async () => {
        const next = await NavCommand.navTakePending();
        if (next) nav.go({route: next.route, payload: next.payload ?? undefined});
      });

      // 注册完整性断言：推迟到子组件的 effect 注册之后；根入口（卡片）是平面出口，不需要 handler
      assertTimer = setTimeout(() => {
        const missing = Object.values(AppEntry).filter((id) => APP_ENTRY_PARENT[id] !== null && !overlays.has(id));
        if (missing.length > 0) {
          console.error(`[routing] 以下入口声明了却没有实现：${missing.join(", ")}`);
        }
      }, 0);
    })();

    return () => {
      mounted = false;
      disposeNav?.();
      unlisten?.();
      uninstallNav();
      uninstallLanding();
      if (assertTimer !== null) clearTimeout(assertTimer);
    };
  });
</script>

<!-- 弹窗开着时客户区变 inert -->
<div class="shell">
  <div class="titlebar-slot">
    <AppTitleBar {window} />
  </div>
  <aside class="sidebar" inert={modalOpen}>
    <nav class="nav" style:--i={activeIndex}>
      <button
        aria-label="点名"
        class="nav-icon"
        class:active={activeCard === AppEntry.rollcall}
        onclick={() => void enterCard(AppEntry.rollcall)}
        title="点名"
      >
        <DiceFourIcon size="24" />
      </button>
      <button
        aria-label="学生管理"
        class="nav-icon"
        class:active={activeCard === AppEntry.studentManagement}
        onclick={() => void enterCard(AppEntry.studentManagement)}
        title="学生管理"
      >
        <UsersIcon size="24" />
      </button>
      <button
        aria-label="历史记录"
        class="nav-icon"
        class:active={activeCard === AppEntry.recordHistory}
        onclick={() => void enterCard(AppEntry.recordHistory)}
        title="历史记录"
      >
        <ClockCounterClockwiseIcon size="24" />
      </button>
      <button
        aria-label="基础数据"
        class="nav-icon"
        class:active={activeCard === AppEntry.metaManagement}
        onclick={() => void enterCard(AppEntry.metaManagement)}
        title="基础数据"
      >
        <BrowserIcon size="24" />
      </button>
    </nav>
    <nav>
      <ScopeButton />
      <SideMenu onabout={() => (aboutOpen = true)} />
    </nav>
  </aside>

  <main class="content" inert={modalOpen}>
    <RollcallPage active={activeCard === AppEntry.rollcall} />
    <RecordHistoryPage active={activeCard === AppEntry.recordHistory} {overlays} />
    <StudentManagementPage active={activeCard === AppEntry.studentManagement} {overlays} />
    <MetaManagementPage active={activeCard === AppEntry.metaManagement} />
  </main>

  <!-- 占位：消息组件进来时往这里长；现在只有一条顶边，不再显示构建信息 -->
  <footer class="footbar" inert={modalOpen}></footer>
</div>

<!-- 关于面板与更新弹窗同层：只读信息，不占地址，故挂在 shell 之外、本地开关 -->
{#if aboutOpen}
  <AboutDialog onclose={() => (aboutOpen = false)} />
{/if}
<!-- 更新弹窗挂在 shell 根：标题栏只留图标（`.titlebar` 的 user-select: none 也不再继承给它） -->
<UpdaterDialog />
<!-- 原生 alert 的替代品：挂在 shell 外，才能盖在页面内的弹窗之上 -->
<MessageDialog />

<style>
  .shell {
    display: grid;
    grid-auto-columns: 48px 1fr;
    grid-template-rows: auto 1fr auto;
    grid-template-areas:
      "titlebar titlebar"
      "sidebar content"
      "footbar footbar";
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--color-page);
    color: var(--text-color-content);
    font-family: var(--font-family-sans);
    font-size: var(--font-size-sm);
  }

  .titlebar-slot {
    grid-area: titlebar;
  }

  /* 侧栏底部：范围按钮与「更多」同属一组动作，间距跟顶部卡片一致 */
  .sidebar > nav:not(.nav) {
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }
</style>
