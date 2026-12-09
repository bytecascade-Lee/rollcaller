<script lang="ts">
  import {onDestroy, onMount} from "svelte";
  import {openUrl} from "@tauri-apps/plugin-opener";
  import logo from "$assets/icon.ico";
  import {AppInfoCommand, AppPathsCommand} from "$commands";
  import type {AppInfo, Arch, OS} from "$types";
  import {DateTimeUtils} from "$utils";

  let {onclose}: {onclose: () => void} = $props();

  const APP_NAME = "自动点名";
  const HOMEPAGE = "https://github.com/bytecascade-Lee/rollcaller";

  /** 取值与 Rust 的 `Display` 一致；`Record<OS, …>` 穷举 */
  const OS_LABEL: Record<OS, string> = {windows: "Windows", macos: "MacOS", linux: "Linux"};
  const ARCH_LABEL: Record<Arch, string> = {x86_64: "X86_64", arm64: "Arm64"};

  let info = $state<AppInfo | null>(null);
  let form = $state("");
  let failed = $state(false);
  let copyState = $state<"idle" | "done" | "error">("idle");
  let closeButton = $state<HTMLButtonElement | null>(null);
  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(async () => {
    closeButton?.focus();
    try {
      const [next, nextForm] = await Promise.all([AppInfoCommand.app_info(), AppPathsCommand.app_form()]);
      info = next;
      form = nextForm;
    } catch (e) {
      console.error("[about] 应用信息加载失败", e);
      failed = true;
    }
  });

  onDestroy(() => clearTimeout(copyTimer));

  function onKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") onclose();
  }

  /** `{分支}@{短哈希}-{提交数}`：三者合并成一条，省出两行给别的字段 */
  function commitRef(): string {
    return info ? `${info.ref_name}@${info.abbreviated_hash}-${info.commit_count}` : "";
  }

  /** 复制内容：第一行软件名，其后每行一个「键: 值」，粘到工单或群里可直接看 */
  function copyText(): string {
    const lines = [APP_NAME];
    if (info) {
      lines.push(
        `版本: ${info.version}`,
        `运行形态: ${form}`,
        `操作系统: ${OS_LABEL[info.os]}`,
        `架构: ${ARCH_LABEL[info.arch]}`,
        `目标平台: ${info.target}`,
        `提交信息: ${commitRef()}`,
        `提交时间: ${DateTimeUtils.format(info.commit_time)}`,
        `构建时间: ${DateTimeUtils.format(info.build_time)}`,
      );
    }
    return lines.join("\n");
  }

  /**
   * [TODO] 剪贴板：暂时只用纯前端 `navigator.clipboard`，失败退到隐藏 textarea + `execCommand`。
   */
  async function copyInfo() {
    const text = copyText();
    // eslint-disable-next-line no-useless-assignment
    let ok = false;
    try {
      await navigator.clipboard.writeText(text);
      ok = true;
    } catch {
      ok = fallbackCopy(text);
    }
    copyState = ok ? "done" : "error";
    clearTimeout(copyTimer);
    copyTimer = setTimeout(() => (copyState = "idle"), 1500);
  }

  function fallbackCopy(text: string): boolean {
    const area = document.createElement("textarea");
    area.value = text;
    area.setAttribute("readonly", "");
    area.style.position = "fixed";
    area.style.opacity = "0";
    document.body.appendChild(area);
    area.select();
    try {
      return document.execCommand("copy");
    } catch {
      return false;
    } finally {
      area.remove();
    }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="overlay" onclick={onclose}>
  <div
    aria-labelledby="about-title"
    aria-modal="true"
    class="dialog about"
    onclick={(e) => e.stopPropagation()}
    role="dialog"
    tabindex="-1"
  >
    <div class="identity">
      <img alt="" class="icon" src={logo} />
      <h3 class="title" id="about-title">{APP_NAME}</h3>
    </div>

    {#if info}
      <!-- 左栏「这台机器装的什么」／右栏「这版是怎么构建出来的」，竖线只作分隔 -->
      <div class="facts">
        <dl>
          <dt>版本</dt>
          <dd>{info.version}</dd>
          <dt>运行形态</dt>
          <dd>{form}</dd>
          <dt>操作系统</dt>
          <dd>{OS_LABEL[info.os]}</dd>
          <dt>架构</dt>
          <dd>{ARCH_LABEL[info.arch]}</dd>
        </dl>
        <dl class="second">
          <dt>目标平台</dt>
          <dd>{info.target}</dd>
          <dt>提交信息</dt>
          <dd>{commitRef()}</dd>
          <dt>提交时间</dt>
          <dd>{DateTimeUtils.format(info.commit_time)}</dd>
          <dt>构建时间</dt>
          <dd>{DateTimeUtils.format(info.build_time)}</dd>
        </dl>
      </div>
    {:else if failed}
      <p class="notice">无法读取应用信息。</p>
    {/if}

    <div class="button-group">
      <button class="button home" onclick={() => void openUrl(HOMEPAGE)} type="button">项目主页</button>
      <button class="button" disabled={info === null} onclick={() => void copyInfo()} type="button">
        {copyState === "done" ? "已复制" : copyState === "error" ? "复制失败" : "复制信息"}
      </button>
      <button bind:this={closeButton} class="button yes" onclick={onclose} type="button">关闭</button>
    </div>
  </div>
</div>

<style>
  /* 两栏 + 长三元组：`.dialog` 默认的 50% 宽不够，也不该占半屏 */
  .dialog.about {
    width: min(32rem, 88vw);
    max-height: 80%;
  }

  .identity {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-xs);
  }

  .identity .title {
    text-align: center;
  }

  .icon {
    width: 48px;
    height: 48px;
    object-fit: contain;
  }

  .facts {
    display: grid;
    grid-template-columns: 0.78fr 1.22fr;
    font-size: var(--font-size-sm);
  }

  .facts dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    align-content: start;
    /* 键是雅黑、值是等宽，两种字体的行框高度不同：默认 stretch 会让各自按行框顶部排，
       基线必然错开。按基线对齐，键与值才落在同一条水平线上 */
    align-items: baseline;
    gap: var(--space-xxs) var(--space-sm);
    margin: 0;
  }

  .facts dl.second {
    padding-left: var(--space-md);
    border-left: var(--border-size-xxs) solid var(--border-color-3);
  }

  .facts dt {
    color: var(--text-color-secondary);
    user-select: none;
  }

  /* 等宽：三元组、哈希、时间、版本号都是标识符，等宽后两栏也自然对齐 */
  .facts dd {
    margin: 0;
    color: var(--text-color-content);
    font-family: var(--font-family-mono);
    font-size: var(--font-size-xs);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .notice {
    margin: 0;
    color: var(--text-color-secondary);
    text-align: center;
  }

  .button-group .home {
    margin-right: auto;
  }
</style>
