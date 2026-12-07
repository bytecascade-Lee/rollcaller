<script lang="ts">
  import {onMount} from "svelte";
  import {CircleNotchIcon, WarningCircleIcon} from "phosphor-svelte";
  import MarkdownView from "$components/common/MarkdownView.svelte";
  import {AppInfoCommand, ProcessCommand} from "$commands";
  import {updateStore, updateUiStore} from "$stores";
  import {UpdateOpen} from "$utils";
  import type {UpdateError, UpdateView} from "$types";
  import {format} from "$utils/DateTimeUtils";

  // 单一数据源
  let view = $derived(updateStore.view);
  /** 三态（available / downloading / downloaded）共用一个候选，字段一起取 */
  let candidate = $derived(
    view.status === "available" || view.status === "downloading" || view.status === "downloaded" ? view.data : null,
  );
  let info = $derived(candidate?.info ?? null);
  let severity = $derived(candidate?.severity ?? null);
  /** 失败阶段：后端的 `type` 本身就是「重试该调哪个命令」，也是文案该说什么的依据 */
  let failure = $derived<UpdateError["type"] | null>(view.status === "error" ? view.data.type : null);
  let failureDetail = $derived(view.status === "error" ? view.data.message : null);
  // 下载进度只存在于 store 的进度槽（Downloading 期有效；后端 Downloading 视图不再带数字）
  let progress = $derived(updateStore.progress);
  let downloaded = $derived(progress.downloaded);
  let total = $derived(progress.total);
  let hasTotal = $derived(total !== null && total > 0);
  let percent = $derived(total !== null && total > 0 ? Math.min(100, Math.round((downloaded / total) * 100)) : 0);
  /** 强制更新：critical 的候选，弹窗不给任何关闭手段 */
  let forced = $derived(updateUiStore.forced);

  /** 当前运行版本（由 app_info 补齐，用来画「旧 → 新」） */
  let currentVersion = $state("");

  /**
   * 解释性文案
   */
  let hint = $derived.by(() => {
    if (!candidate) return null;
    if (candidate.severity === "critical") {
      return candidate.reason === "force"
        ? "此更新为紧急更新，已忽略你设置的版本更新门槛，必须完成安装后才能继续使用。"
        : "此更新为紧急更新，必须完成安装后才能继续使用。";
    }
    if (candidate.severity === "important" && candidate.reason === "exempt") {
      return "此更新被标记为「重要」，已忽略你设置的版本更新门槛。";
    }
    return null;
  });

  /**
   * 阶段标题：一句话说清「现在在干什么 / 什么失败了」。
   * 失败不再另起一段「检查更新失败，可重试」——那句话只是标题的复述。
   */
  let title = $derived.by(() => {
    switch (view.status) {
      case "checking":
        return "正在检查更新";
      case "available":
        return "发现新版本";
      case "downloading":
        return "正在下载更新";
      case "downloaded":
        return "更新已就绪";
      case "upToDate":
        return "已是最新版本";
      case "error":
        if (failure === "download") return "下载失败";
        if (failure === "install") return "安装失败";
        return "检查更新失败";
      default:
        return "检查更新";
    }
  });

  let versionPath = $derived(
    info ? (currentVersion ? `v${currentVersion} → v${info.version}` : `v${info.version}`) : null,
  );

  let metaText = $derived.by((): string | null => {
    switch (view.status) {
      case "available": {
        const parts = [versionPath, info?.date ? `发布于 ${format(info.date)}` : null].filter(
          (part): part is string => !!part,
        );
        return parts.length > 0 ? parts.join("\n") : null;
      }
      case "downloading":
        return versionPath;
      case "downloaded": {
        const parts = [versionPath, "安装后自动重启"].filter((part): part is string => !!part);
        return parts.join("\n");
      }
      case "upToDate":
        return currentVersion ? `当前版本 v${currentVersion}` : null;
      default:
        return null;
    }
  });

  let progressLabel = $derived(
    hasTotal ? `${percent}%` : downloaded > 0 ? `${Math.round(downloaded / 1048576)} MB` : "下载中",
  );

  function dedent(text: string): string {
    const lines = text.split(/\r?\n/);
    const indents = lines.filter((line) => line.trim() !== "").map((line) => line.length - line.trimStart().length);
    const width = Math.min(...indents);
    if (!Number.isFinite(width) || width === 0) return text;
    return lines.map((line) => (line.trim() === "" ? "" : line.slice(width))).join("\n");
  }

  let notes = $derived(dedent(info?.notes ?? ""));
  let hasNotes = $derived(notes.trim() !== "");

  let hasBody = $derived(
    updateStore.lastError !== null ||
      view.status === "checking" ||
      view.status === "error" ||
      (candidate !== null && (hint !== null || hasNotes)),
  );

  const STAGE_PREFIXES: Record<UpdateError["type"], readonly string[]> = {
    check: ["检查更新失败：", "检查更新失败:", "检查更新失败"],
    download: ["下载失败：", "下载失败:", "下载失败"],
    install: ["应用更新失败：", "应用更新失败:", "安装失败：", "安装失败", "更新失败：", "更新失败"],
  };

  let errorDetail = $derived.by(() => {
    if (!failureDetail) return "";
    const raw = failureDetail.trim();
    const prefixes = failure ? STAGE_PREFIXES[failure] : [];
    const hit = prefixes.find((prefix) => raw.startsWith(prefix));
    const stripped = hit ? raw.slice(hit.length).trim() : raw;
    return stripped || raw;
  });

  /** 失败提示只回答「接下来怎么办」，不重复「什么失败了」 */
  let errorAdvice = $derived.by(() => {
    switch (failure) {
      case "check":
        return "请检查网络连接后重试。";
      case "download":
        return "可重试下载；若反复失败，请检查网络连接与磁盘剩余空间。";
      case "install":
        return "可重试安装；若仍失败，请完全退出应用后再启动重试。";
      default:
        return "请稍后重试。";
    }
  });

  let retryLabel = $derived(failure === "download" ? "重试下载" : failure === "install" ? "重试安装" : "重新检查");

  let installing = $state(false);

  // 上一次视图的阶段，`null` = 启动恢复现场
  let prevStatus: UpdateView["status"] | null = null;

  $effect(() => {
    const next = view;
    if (UpdateOpen.shouldAutoOpen(prevStatus, next)) updateUiStore.show();
    prevStatus = next.status;
  });

  /** Esc 关闭；强制更新期间 `hide()` 是 no-op，所以这里不用再判一次 */
  function onKeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !updateUiStore.open) return;
    updateUiStore.hide();
  }

  function checkNow() {
    if (view.status === "checking" || view.status === "downloading") return;
    void updateStore.check();
  }

  async function download() {
    if (view.status !== "available") return;
    await updateStore.download();
  }

  async function cancelDownload() {
    await updateStore.cancel();
    updateUiStore.hide();
  }

  async function installAndRestart() {
    if (view.status !== "downloaded" || installing) return;
    installing = true;
    try {
      await updateStore.install();
    } finally {
      installing = false;
    }
  }

  function retryAction() {
    if (failure === "check") void updateStore.check();
    else if (failure === "download") void updateStore.download();
    else if (failure === "install") void updateStore.install();
  }

  onMount(async () => {
    const info = await AppInfoCommand.app_info();
    currentVersion = info.version;
  });
</script>

{#snippet releaseNotes()}
  {#if hasNotes}
    <div class="changelog">
      <MarkdownView markdown={notes} />
    </div>
  {/if}
{/snippet}

{#snippet progressSlot()}
  <!-- 下载进度即按钮本身：左侧涨满的水位 + 居中的百分比，两层文字用 clip-path 分色 -->
  <div
    aria-label="下载进度"
    aria-valuemax={100}
    aria-valuemin={0}
    aria-valuenow={hasTotal ? percent : undefined}
    class="progress-slot"
    role="progressbar"
    style:--progress={percent + "%"}
  >
    <span aria-hidden="true" class="fill"></span>
    <span class="label">{progressLabel}</span>
    <span aria-hidden="true" class="label-clip">{progressLabel}</span>
  </div>
{/snippet}

<svelte:window onkeydown={onKeydown} />

{#if updateUiStore.open}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="overlay" onclick={() => updateUiStore.hide()}>
    <div
      aria-labelledby="updater-dialog-title"
      aria-modal="true"
      class="dialog"
      class:checking={view.status === "checking"}
      onclick={(e) => e.stopPropagation()}
      role="dialog"
      tabindex="-1"
    >
      <div class="dialog-header">
        <div class="title-row">
          <h3 class="title" id="updater-dialog-title">{title}</h3>
          {#if severity === "critical"}
            <span class="severity-badge critical">紧急更新</span>
          {:else if severity === "important"}
            <span class="severity-badge important">重要更新</span>
          {/if}
        </div>
        {#if metaText}
          <p class="subtitle">{metaText}</p>
        {/if}
      </div>

      {#if hasBody}
        <div class="body">
          {#if view.status === "checking"}
            <div class="loading-line">
              <CircleNotchIcon class="spin" size={16} />
              <span>正在连接更新服务器…</span>
            </div>
          {:else if view.status === "error"}
            <div class="alert" role="alert">
              <span class="alert-icon"><WarningCircleIcon size={18} weight="fill" /></span>
              <div class="alert-body">
                <p class="alert-message">{errorDetail}</p>
                <p class="alert-advice">{errorAdvice}</p>
              </div>
            </div>
          {:else}
            {#if hint}
              <p class="notice" class:urgent={severity === "critical"}>{hint}</p>
            {/if}
            {@render releaseNotes()}
            {#if view.status === "downloading" && forced}
              <p class="notice">更新过程中无法取消，请保持网络连接。</p>
            {/if}
          {/if}

          <!-- 入口拒绝类错误，与上面的业务失败分开说 -->
          {#if updateStore.lastError}
            <p class="notice error">{updateStore.lastError}</p>
          {/if}
        </div>
      {/if}

      <div class="button-group">
        {#if forced}
          <!-- 强制更新：不给「关掉弹窗继续用旧版本」，但必须留一条退出进程的路 -->
          <button class="button error" type="button" onclick={() => void ProcessCommand.exit()}>退出应用</button>
          <!-- 重新检查是合法的逃生口：服务端撤回 critical 后，弹窗自然解除强制 -->
          <button class="button" disabled={view.status !== "available"} type="button" onclick={checkNow}>重新检查</button>
          {#if view.status === "available"}
            <button class="button yes" type="button" onclick={() => void download()}>
              立即更新
            </button>
          {:else if view.status === "downloading"}
            {@render progressSlot()}
          {:else if view.status === "downloaded"}
            <button
              class="button yes"
              disabled={installing}
              type="button"
              onclick={() => void installAndRestart()}
            >
              {installing ? "更新中..." : "更新并重启"}
            </button>
          {/if}
        {:else}
          <button class="button" disabled={installing} type="button" onclick={() => updateUiStore.hide()}>
            {#if view.status === "downloading"}
              后台下载
            {:else if view.status === "downloaded"}
              稍后
            {:else}
              关闭
            {/if}
          </button>

          {#if view.status === "available"}
            <button class="button" type="button" onclick={checkNow}>重新检查</button>
            <button class="button yes" type="button" onclick={() => void download()}>
              下载
            </button>
          {:else if view.status === "downloading"}
            <button class="button warn" type="button" onclick={() => void cancelDownload()}>取消下载</button>
            {@render progressSlot()}
          {:else if view.status === "downloaded"}
            <button
              class="button yes"
              disabled={installing}
              type="button"
              onclick={() => void installAndRestart()}
            >
              {installing ? "更新中..." : "更新并重启"}
            </button>
          {:else if view.status === "error"}
            <button class="button yes" type="button" onclick={retryAction}>{retryLabel}</button>
          {:else if view.status === "upToDate" || view.status === "idle"}
            <button class="button yes" type="button" onclick={checkNow}>检查更新</button>
          {/if}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .dialog {
    width: clamp(26rem, 68vw, 60rem);
    max-height: 58vh;
    /* 滚动交给 .body：按钮组因此钉在底部，不随正文一起滚走 */
    overflow: hidden;
  }

  /*
   * 检查更新只有一行字，弹窗会缩成一条，滚动条一出现就反复闪。
   * 补到「检查更新失败」那一屏的高度即可——不能写成 .dialog 的全局 min-height，
   * 那会把出错、下载完成这些本该紧凑的状态一起撑高。
   */
  .dialog.checking {
    min-height: 14.5rem;
  }

  .dialog-header {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--space-xxs);
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  /* 标题下的次要行：紧贴标题，不像正文段落那样另起一段 */
  .subtitle {
    margin: 0;
  }

  .severity-badge {
    display: inline-flex;
    align-items: center;
    padding: 0 var(--space-xs);
    border-radius: var(--radius-md);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-medium);
    line-height: 1.7;
    user-select: none;
  }

  .severity-badge.critical {
    background: color-mix(in srgb, var(--intent-danger) 12%, transparent);
    color: var(--intent-danger);
  }

  .severity-badge.important {
    background: color-mix(in srgb, var(--color-warn) 22%, transparent);
    color: color-mix(in srgb, var(--color-warn) 42%, var(--on-surface));
  }

  /*
   * 正文：留白、间距都归这里，弹窗本身只用一条 gap 把「头 / 正文 / 按钮」分开。
   *
   * 这里是唯一的滚动容器，高度必须由弹窗分配（`flex: 1 1 auto`）而不是由内容撑出来：
   * 内容撑高度时，滚动条一出现就压缩宽度、宽度又让内容重新换行、高度再变，滚动条
   * 随之反复出现/消失——那个「来回闪烁的空滑轨」就是这么来的。高度稳定后它只会在
   * 真正装不下时出现一次。`min-height: 0` 是允许它收缩到 0 的前提。
   */
  .body {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    gap: var(--space-sm);
    min-height: 0;
    overflow-y: auto;
  }

  /* 按钮永远贴底：正文短时空白留在正文与按钮之间，而不是按钮下面 */
  .button-group {
    margin-top: auto;
  }

  .notice {
    margin: 0;
    padding-left: var(--space-sm);
    border-left: var(--border-size-xs) solid var(--border-color-3);
    font-size: var(--font-size-xs);
    line-height: 1.7;
    color: var(--on-surface-muted);
    user-select: none;
  }

  .notice.urgent {
    border-left-color: var(--intent-danger);
  }

  .notice.error {
    border-left-color: var(--intent-danger);
    color: var(--color-error);
  }

  .loading-line {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    color: var(--on-surface-muted);
    font-size: var(--font-size-sm);
  }

  /* 说明正文：不再自设高度与滚动，长文交给弹窗自身的滚动条，免得叠出两层滚动 */
  .changelog {
    padding: var(--space-sm) 0 var(--space-xxs) var(--space-md);
    border-left: var(--border-size-xs) solid var(--border-color-3);
  }

  /* 首尾元素不再各带一段外边距，否则与上方提示、下方按钮之间会多出空档 */
  .changelog :global(.markdown-body > :first-child) {
    margin-top: 0;
  }

  .changelog :global(.markdown-body > :last-child) {
    margin-bottom: 0;
  }

  .alert {
    display: flex;
    align-items: flex-start;
    gap: var(--space-sm);
    padding: var(--space-sm) var(--space-md);
    border-left: var(--border-size-sm) solid var(--intent-danger);
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--intent-danger) 7%, var(--color-page));
  }

  .alert-icon {
    flex-shrink: 0;
    margin-top: 1px;
    color: var(--intent-danger);
  }

  .alert-body {
    min-width: 0;
  }

  .alert-message {
    margin: 0;
    font-size: var(--font-size-sm);
    line-height: 1.6;
    color: var(--on-surface);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .alert-advice {
    margin: var(--space-xxs) 0 0;
    font-size: var(--font-size-xs);
    line-height: 1.6;
    color: var(--on-surface-subtle);
    user-select: none;
  }

  /*
   * 进度槽：外观与主按钮同尺寸，内部是「水位」。
   * - `.fill` 从左涨到 `--progress`；右端接一条「水头」：波浪边界来自一张 10×24 的 SVG 瓦片，
   *   纵向平铺后用 `mask-position` 位移一个周期，边界就变成一条上下涌动的水波线。
   * - 文字两层：浅色槽上用主色，水位压过的地方用 `clip-path` 裁一刀换成反白色。
   */
  .progress-slot {
    position: relative;
    display: inline-flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: center;
    min-width: 7.5rem;
    padding: var(--space-xs) var(--space-md);
    overflow: hidden;
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--color-primary) 12%, var(--color-page));
    color: var(--color-primary);
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
    font-variant-numeric: tabular-nums;
    user-select: none;
    cursor: default;
  }

  .fill {
    /* 水体渐变：水头要跟它无缝拼接，所以两边共用同一条渐变 */
    --water: linear-gradient(
      180deg,
      color-mix(in srgb, var(--color-primary) 84%, var(--on-primary)) 0%,
      var(--color-primary) 55%,
      color-mix(in srgb, var(--color-primary) 88%, #000) 100%
    );
    /* 波浪瓦片：左半实心接住水体，右侧是一条正弦边 */
    --wave: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='10' height='24' viewBox='0 0 10 24'%3E%3Cpath d='M0 0H5Q8 3 8 6Q8 9 5 12Q2 15 2 18Q2 21 5 24H0Z' fill='%23000'/%3E%3C/svg%3E");

    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    z-index: var(--layer-base);
    width: var(--progress);
    border-radius: var(--radius-sm) 0 0 var(--radius-sm);
    background-image: var(--water);
    transition: width 420ms var(--transition-ease-out);
  }

  /* 水头：贴在 `--progress` 处（`left: 100%` 是水体自己的右沿），宽度就是波浪的振幅范围 */
  .fill::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 100%;
    width: 10px;
    background-image: var(--water);
    -webkit-mask-image: var(--wave);
    -webkit-mask-size: 10px 24px;
    -webkit-mask-repeat: repeat-y;
    mask-image: var(--wave);
    mask-size: 10px 24px;
    mask-repeat: repeat-y;
    animation: water-wave 1.6s linear infinite;
  }

  .label {
    position: relative;
    z-index: var(--layer-card);
  }

  .label-clip {
    position: absolute;
    inset: 0;
    z-index: var(--layer-dropdown);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--on-primary);
    clip-path: inset(0 calc(100% - var(--progress) - 5px) 0 0);
    transition: clip-path 420ms var(--transition-ease-out);
  }

  @keyframes water-wave {
    from {
      -webkit-mask-position: 0 0;
      mask-position: 0 0;
    }

    to {
      -webkit-mask-position: 0 -24px;
      mask-position: 0 -24px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .fill::after {
      animation: none;
    }
  }
</style>
