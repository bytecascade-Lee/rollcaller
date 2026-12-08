<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
  import {leaveGuard} from "$stores/leaveGuard.svelte";
  import {messageStore} from "$stores/messageStore.svelte";
  import type {FileType, ImportChoices, ImportPlan, SheetPreview, StudentOverlayName} from "$types";
  import {Result} from "$types";
  import {open} from "@tauri-apps/plugin-dialog";
  import type {EntryRegistry} from "$routing/registry";
  import type {AppEntryPayload} from "$routing/app/entries.generated";
  import {AppEntry} from "$routing/app/entries.generated";
  import {HelpRoute} from "$routing/help/entries.generated";
  import {nav} from "$routing/nav";
  import {ImportCommand} from "$commands";
  import {
    ArrowLeftIcon,
    CheckCircleIcon,
    FileXlsIcon,
    InfoIcon,
    QuestionIcon,
    UploadSimpleIcon,
    WarningCircleIcon,
    XCircleIcon,
  } from "phosphor-svelte";
  import {appNavigate} from "$routing/app/navigate";
  import {recordStore} from "$stores";
  import PreviewTable from "./import/PreviewTable.svelte";
  import PlanTable from "./import/PlanTable.svelte";
  import ConflictPanel from "./import/ConflictPanel.svelte";
  import {blockedCount, hasBlockers, pendingCount, writableCount} from "./import/plan-meta";

  let {overlays}: {overlays: EntryRegistry<StudentOverlayName, AppEntryPayload>} = $props();

  /** 三步的名字：左上角圆圈后面那一句 */
  const STEP_LABELS = ["选择文件", "预览与列映射", "确认并导入"];

  // 预览：一次拿回文件里的全部工作表（每张表自带前若干行与行列数）
  let sheets = $state<SheetPreview[]>([]);
  let activeSheetName = $state("");
  // 当前工作表；切换工作表只是换数据源，不再走 IPC
  let previewData = $derived(sheets.find((s) => s.name === activeSheetName) ?? sheets[0] ?? null);
  let filePath = $state("");
  let studentNoColumnIndex = $state(0);
  let nameColumnIndex = $state(1);
  let headerRows = $state(0);
  // 向导步骤：1 选择文件 → 2 配置列映射 → 3 确认清单并导入
  let step = $state(1);
  let isVisible = $state(false);

  let isPreviewing = $state(false);
  /** 打开时把焦点收进工作区：下面的工具栏此刻是 `inert`，焦点扔在外面等于让它消失 */
  let backButton = $state<HTMLButtonElement | undefined>(undefined);
  let isPlanning = $state(false);
  let isImporting = $state(false);
  let importSucceeded = $state(false);
  let message = $state<{type: Result; content: string} | null>(null);
  // 预检清单：后端逐行判定后的投影，null 表示尚未生成
  let planState = $state<ImportPlan | null>(null);
  // 只有「人来决定」的部分回传后端，其余一律自动判定
  let choices = $state<ImportChoices>({overwrite: {}, adopt: {}});
  // 每次重算递增，用来丢弃后发先至的旧响应
  let planSeq = 0;

  /** 当前工作表是否有可导入的数据：空表不出表头箭头，只显示空态提示 */
  let hasData = $derived((previewData?.total_rows ?? 0) > 0 && (previewData?.total_columns ?? 0) > 0);

  let configValid = $derived(
    previewData != null &&
      filePath !== "" &&
      studentNoColumnIndex >= 0 &&
      nameColumnIndex >= 0 &&
      studentNoColumnIndex !== nameColumnIndex &&
      headerRows >= 0 &&
      headerRows < (previewData?.total_rows ?? 0),
  );
  let fileName = $derived(filePath.split(/[\\/]/).pop() || filePath);
  // 清单是否还能直接导入（null 也算"不能"，因为还没有判定结果）
  let planBlocked = $derived(planState === null || hasBlockers(planState));
  // 本次真正会写入的条数
  let writable = $derived(planState === null ? 0 : writableCount(planState));
  let pending = $derived(planState === null ? 0 : pendingCount(planState));
  let blocked = $derived(planState === null ? 0 : blockedCount(planState));
  /** 右栏只在「有行要当场拍板」时出现：单纯告知的阻断提示留在表格下方 */
  let hasRail = $derived(pending > 0);

  function emptyChoices(): ImportChoices {
    return {overwrite: {}, adopt: {}};
  }

  function resetState() {
    sheets = [];
    activeSheetName = "";
    filePath = "";
    studentNoColumnIndex = 0;
    nameColumnIndex = 1;
    headerRows = 0;
    step = 1;
    message = null;
    planState = null;
    choices = emptyChoices();
    planSeq += 1;
    isPreviewing = false;
    isPlanning = false;
    isImporting = false;
    importSucceeded = false;
  }

  /**
   * 打开导入向导
   */
  async function openDialog(prefill?: {path: string; format: FileType}) {
    resetState();
    isVisible = true;
    if (prefill == null || prefill.format !== "Excel") return;
    filePath = prefill.path;
    await preview();
    if (previewData) step = 2;
  }

  function close() {
    isVisible = false;
    resetState();
  }

  /** 有没有「走了就白干」的东西：文件已经解析出来，但还没导完 */
  function dirty() {
    return sheets.length > 0 && !importSucceeded;
  }

  /**
   * 返回学生管理
   *
   * 关闭是导航（地址回退到父级），不是本地状态；`close()` 只留给注册表执行真正的隐藏。
   * 走过 `leaveGuard`：侧边栏与这里共用同一个守卫，不会出现两条不一致的退出路径
   */
  async function requestClose() {
    if (!(await leaveGuard.allow())) return;
    appNavigate.leave(AppEntry.importStudent);
  }

  async function chooseFile() {
    try {
      const selected = await open({
        multiple: false,
        filters: [{name: "Excel", extensions: ["xlsx", "xls"]}],
      });
      if (!selected) {
        console.debug("[import] 用户取消了文件选择");
        return;
      }
      filePath = selected;
      await preview();
      // 选择文件后自动预览并跳转到步骤二
      if (previewData) step = 2;
    } catch (e) {
      message = {type: Result.Error, content: "选择文件失败：" + e};
    }
  }

  /** 按默认列序重置映射：第 1 列学号、第 2 列姓名（列数不足则留空待配） */
  function applyDefaultMapping() {
    const columns = previewData?.total_columns ?? 0;
    studentNoColumnIndex = columns > 0 ? 0 : -1;
    nameColumnIndex = columns > 1 ? 1 : -1;
    headerRows = 0;
  }

  /** 越界索引回退到合法值，避免列数变化后映射失效 */
  function clampMapping() {
    const columns = previewData?.total_columns ?? 0;
    const rows = previewData?.total_rows ?? 0;
    if (studentNoColumnIndex >= columns) studentNoColumnIndex = columns > 0 ? 0 : -1;
    if (nameColumnIndex >= columns) nameColumnIndex = columns > 1 ? 1 : -1;
    if (headerRows >= rows) headerRows = Math.max(0, rows - 1);
  }

  /**
   * 预览文件（一次读回全部工作表）。resetSelection=true 时回到第一张表并按默认列序重置映射（选择新文件）；
   * 向导内重新校验时传 false，保留用户已选的表与映射。
   */
  async function preview(resetSelection = true) {
    if (!filePath) return;
    isPreviewing = true;
    message = null;
    planState = null;
    choices = emptyChoices();
    importSucceeded = false;
    try {
      sheets = await ImportCommand.preview(filePath);
      if (resetSelection || !sheets.some((s) => s.name === activeSheetName)) {
        activeSheetName = sheets[0]?.name ?? "";
      }
      if (resetSelection) {
        applyDefaultMapping();
      } else {
        clampMapping();
      }
    } catch (e) {
      sheets = [];
      activeSheetName = "";
      message = {type: Result.Error, content: "预览失败：" + e};
    } finally {
      isPreviewing = false;
    }
  }

  /** 切换工作表：换了一张表的结构，列映射、表头行数与已做的选择一律重置（不走 IPC） */
  function onSheetChange(name: string) {
    activeSheetName = name;
    applyDefaultMapping();
    onConfigChange();
  }

  /** 步骤二「生成导入清单」：进入步骤三并拉一次预检，让用户看着清单再决定导不导 */
  async function goPlan() {
    if (!configValid || isPlanning) return;
    step = 3;
    await replan();
  }

  /** 列映射变化后，之前的处置结论与选择都不再适用 */
  function onConfigChange() {
    planState = null;
    choices = emptyChoices();
    planSeq += 1;
  }

  /**
   * 重新生成清单
   *
   * 用户每改一次选择都要重算：覆写某行可能连带改变另一行的判定（姓名裁决后再撞上库中同号记录）。
   * 判定只有后端一份，前端绝不本地推演。
   */
  async function replan() {
    const sheet = previewData;
    if (!configValid || sheet === null) return;
    const seq = ++planSeq;
    isPlanning = true;
    try {
      const next = await ImportCommand.plan(
        filePath,
        sheet.name,
        headerRows,
        studentNoColumnIndex,
        nameColumnIndex,
        $state.snapshot(choices),
      );
      if (seq !== planSeq) return;
      planState = next;
    } catch (e) {
      if (seq !== planSeq) return;
      planState = null;
      message = {type: Result.Error, content: "生成清单失败：" + e};
    } finally {
      if (seq === planSeq) isPlanning = false;
    }
  }

  async function chooseOverwrite(studentNo: string, overwrite: boolean) {
    choices.overwrite[studentNo] = overwrite;
    await replan();
  }

  /** 一次改完所有待决行再重算一次：逐条调用会触发 N 次 IPC，且中间的半成品计划没有意义 */
  async function chooseOverwriteAll(overwrite: boolean) {
    for (const row of planState?.rows ?? []) {
      if (row.action === "Decide") choices.overwrite[row.student_no] = overwrite;
    }
    await replan();
  }

  async function chooseAdopt(studentNo: string, name: string) {
    choices.adopt[studentNo] = name;
    await replan();
  }

  /** 「放弃选择」：明确告诉用户下一步该做什么，而不是让按钮无声地没反应 */
  function giveUp() {
    message = {
      type: Result.Info,
      content: "清单里已标出需要修改的行号，改完 Excel 后重新导入即可。",
    };
  }

  function onHeaderRowsChange(rows: number) {
    if (rows === headerRows) return;
    headerRows = rows;
    onConfigChange();
  }

  /** 表头下拉选择列角色（"" = 取消映射） */
  function onHeaderRoleChange(colIndex: number, role: string) {
    if (role === "student_no") {
      studentNoColumnIndex = colIndex;
      if (nameColumnIndex === colIndex) nameColumnIndex = -1;
    } else if (role === "name") {
      nameColumnIndex = colIndex;
      if (studentNoColumnIndex === colIndex) studentNoColumnIndex = -1;
    } else {
      if (studentNoColumnIndex === colIndex) studentNoColumnIndex = -1;
      if (nameColumnIndex === colIndex) nameColumnIndex = -1;
    }
    onConfigChange();
  }

  /** 导入成功后的那句话：写进去多少 != 文件里有多少行，差额必须说清楚 */
  function describeImport(written: {inserted: number; restored: number; overwritten: number}): string {
    const plan = planState;
    if (plan !== null && plan.rows.length === 0) {
      return "工作表里没有可导入的数据行。";
    }
    const skipped = plan?.rows.filter((row) => row.action === "Skip" || row.action === "Retain").length ?? 0;
    const folded = plan?.rows.filter((row) => row.action === "Duplicate" || row.action === "Rejected").length ?? 0;

    const total = written.inserted + written.restored + written.overwritten;
    if (total === 0) {
      return "名单里的人都已在册，没有需要写入的记录。";
    }
    const parts = [`新增 ${written.inserted}`];
    if (written.restored > 0) parts.push(`恢复 ${written.restored}`);
    if (written.overwritten > 0) parts.push(`覆写 ${written.overwritten}`);
    if (skipped > 0) parts.push(`跳过 ${skipped}`);
    if (folded > 0) parts.push(`去重 ${folded}`);
    return `已导入：${parts.join(" · ")}。`;
  }

  async function runImport() {
    // 先取出当前工作表，避免 await 之后再读派生值
    const sheet = previewData;
    if (!configValid || isImporting || isPlanning || sheet === null || planState === null) return;
    if (hasBlockers(planState)) return;

    // 后端只记 sheet 与解析条数，列映射与选择次数只有前端知道
    console.info(
      "[import] 确认导入",
      `sheet=${sheet.name}`,
      `表头=${headerRows}`,
      `学号列=${studentNoColumnIndex}`,
      `姓名列=${nameColumnIndex}`,
      `将写入=${writableCount(planState)}`,
      `覆写决策=${Object.keys(choices.overwrite).length}`,
      `姓名裁决=${Object.keys(choices.adopt).length}`,
    );
    isImporting = true;
    message = null;
    try {
      const result = await ImportCommand.load(
        filePath,
        sheet.name,
        headerRows,
        studentNoColumnIndex,
        nameColumnIndex,
        $state.snapshot(choices),
      );
      if (result.type === "Blocked") {
        // 执行时重新判定过，以新计划为准（文件或库在预览之后被改动过）
        planState = result.data;
        message = {type: Result.Warning, content: "还有未处理的行，本次一条都没有写入。"};
        return;
      }
      const outcome = result.data;
      await studentStore.load();
      await recordStore.load();
      importSucceeded = true;
      message = {
        type: Result.Success,
        content: describeImport({
          inserted: outcome.inserted.length,
          restored: outcome.restored.length,
          overwritten: outcome.overwritten.length,
        }),
      };
    } catch (e) {
      message = {type: Result.Error, content: "导入失败：" + e};
    } finally {
      isImporting = false;
    }
  }

  $effect(() => {
    overlays.register(AppEntry.importStudent, {
      open: openDialog,
      close,
    });
    return () => overlays.unregister(AppEntry.importStudent);
  });

  // 有未落库的进度时，离开先问一句：侧边栏与「返回」按钮共用这个守卫
  $effect(() => {
    if (!isVisible) return;
    return leaveGuard.hold(async () => {
      if (!dirty()) return true;
      return messageStore.confirm("离开会丢弃这次导入，清单里已做的处置也不会保存。", {
        confirm: "丢弃并离开",
        cancel: "留在本页",
      });
    });
  });

  // 打开即把焦点收到「返回」上：工作区盖住了整页，焦点留在被盖住的工具栏上没有任何意义
  $effect(() => {
    if (isVisible) backButton?.focus();
  });
</script>

{#if isVisible}
  <!-- 页内工作区：盖住整页（含工具栏），不是模态——侧边栏与底栏仍然可用 -->
  <section class="workspace" aria-label="导入学生">
    <header class="ws-head">
      <button
        type="button"
        class="icon-button"
        bind:this={backButton}
        aria-label="返回学生管理"
        title="返回学生管理"
        onclick={() => void requestClose()}
        disabled={isImporting}
      >
        <ArrowLeftIcon size={20} />
      </button>
      <h3 class="ws-title">导入学生</h3>
      <span class="ws-step">
        <!-- 进度就是左上角这个数字：不用横贯整行的进度条占地方 -->
        <span class="ws-step-no">{step}</span>
        {STEP_LABELS[step - 1]}
      </span>
      <div class="ws-meta">
        {#if step === 3 && planState && !isPlanning}
          <span class="ws-count">
            将写入 {writable} 条{pending + blocked > 0 ? ` · ${pending + blocked} 条待处理` : ""}
          </span>
        {/if}
        {#if fileName}
          <span class="ws-file" title={filePath}>{fileName}</span>
        {/if}
      </div>
    </header>

    <div class="ws-body">
      {#if step === 1}
        <!-- 步骤一：选文件就是这一步的全部动作，不给多余按钮 -->
        <div class="picker-wrap">
          <button type="button" class="picker" onclick={chooseFile} disabled={isPreviewing}>
            {#if isPreviewing}
              <span class="spinner" aria-hidden="true"></span>
              <span class="picker-title">正在读取文件...</span>
            {:else}
              <span class="picker-icon"><FileXlsIcon size="40" weight="duotone" /></span>
              <span class="picker-title">选择 Excel 文件</span>
              <span class="picker-hint">需要「学号」「姓名」两列</span>
              <span class="picker-hint">支持 .xlsx / .xls</span>
            {/if}
          </button>
        </div>
      {:else if step === 2}
        <!-- 步骤二：预览 + 列映射。表格是这一步唯一的滚动者 -->
        <section class="ws-section">
          <div class="ws-subhead">
            {#if sheets.length > 1}
              <select
                class="sheet-select"
                value={activeSheetName}
                onchange={(e) => onSheetChange(e.currentTarget.value)}
                aria-label="选择要导入的工作表"
                title="选择要导入的工作表"
              >
                {#each sheets as sheet (sheet.name)}
                  <option value={sheet.name}>{sheet.name}</option>
                {/each}
              </select>
            {/if}
            {#if hasData}
              <span>在第一列拖动箭头忽略表头；在表头下拉选择「学号 / 姓名」列</span>
            {/if}
          </div>

          {#if isPreviewing}
            <div class="loading-box">
              <span class="spinner" aria-hidden="true"></span>
              <span>正在读取文件...</span>
            </div>
          {:else if previewData && !hasData}
            <!-- 空工作表：不给表头箭头，也不给列映射，直接说没有任何数据 -->
            <div class="state">
              <InfoIcon size={18} />
              <span class="text-subtitle">此工作表无任何数据</span>
            </div>
          {:else if previewData}
            <PreviewTable
              {previewData}
              {studentNoColumnIndex}
              {nameColumnIndex}
              {headerRows}
              disabled={isPreviewing}
              onRoleChange={onHeaderRoleChange}
              {onHeaderRowsChange}
            />
          {:else}
            <div class="state">
              <WarningCircleIcon size={18} />
              <span class="text-subtitle error">预览失败，请重新选择文件</span>
            </div>
          {/if}
        </section>
      {:else if isPlanning}
        <div class="loading-box">
          <span class="spinner" aria-hidden="true"></span>
          <span>正在生成清单...</span>
        </div>
      {:else if planState === null}
        <div class="state">
          <WarningCircleIcon size={18} />
          <span class="text-subtitle error">清单生成失败，请返回上一步重试</span>
        </div>
      {:else}
        <!-- 步骤三：左边逐行核对，右边处理需要拍板的那几行——两者并列，不互相挤高度 -->
        <div class="plan-layout">
          <section class="plan-main">
            <PlanTable plan={planState} />
            {#if blocked > 0}
              <div class="notice">
                <InfoIcon size={16} />
                <span class="text-subtitle">{blocked} 行只能在 Excel 或学生管理里处理（已在清单中标红）</span>
              </div>
            {/if}
          </section>
          {#if hasRail}
            <aside class="plan-rail" aria-label="需要处理的清单项">
              <ConflictPanel
                plan={planState}
                {choices}
                disabled={isPlanning || isImporting || importSucceeded}
                onOverwrite={chooseOverwrite}
                onOverwriteAll={chooseOverwriteAll}
                onAdopt={chooseAdopt}
                onGiveUp={giveUp}
              />
            </aside>
          {/if}
        </div>
      {/if}

      <!-- 结果消息：所有步骤可见，避免预览/导入报错时用户看不到提示 -->
      {#if message}
        <div
          class="alert"
          class:alert-success={message.type == Result.Success}
          class:alert-error={message.type == Result.Error}
          class:alert-warning={message.type == Result.Warning}
          class:alert-info={message.type == Result.Info}
          role="status"
        >
          {#if message.type == Result.Success}
            <CheckCircleIcon size={18} />
          {:else if message.type == Result.Error}
            <XCircleIcon size={18} />
          {:else if message.type == Result.Warning}
            <WarningCircleIcon size={18} />
          {:else}
            <InfoIcon size={18} />
          {/if}
          <span>{message.content}</span>
        </div>
      {/if}
    </div>

    <footer class="ws-foot">
      <!-- 帮助按钮指向「批量导入 → 导入步骤」，跨窗口由路由自己转发 -->
      <button
        class="icon-button"
        type="button"
        aria-label="查看帮助"
        title="查看帮助"
        onclick={() => nav.go({route: HelpRoute.batchImportImportSteps})}
      >
        <QuestionIcon size={18} />
      </button>
      <div class="ws-actions">
        {#if step > 1}
          <button
            type="button"
            class="button"
            onclick={() => (step = step === 3 ? 2 : 1)}
            disabled={isImporting || isPlanning || importSucceeded}
          >
            上一步
          </button>
        {/if}
        {#if step === 2}
          <button type="button" class="button yes" onclick={goPlan} disabled={!configValid || isPlanning}>
            {#if isPlanning}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
            {/if}
            生成导入清单
          </button>
        {:else if step === 3}
          {#if importSucceeded}
            <!-- 导完不自动消失：全屏页面自己跑掉会让人失去方向 -->
            <button type="button" class="button yes" onclick={() => void requestClose()}>返回学生名单</button>
          {:else if planBlocked}
            <!-- 还有阻断项：一条都不会写，按钮只作状态说明，原因在下方提示里 -->
            <button type="button" class="button yes" disabled>导入学生</button>
          {:else if writable > 0}
            <button type="button" class="button yes" onclick={runImport} disabled={isImporting || isPlanning}>
              {#if isImporting}
                <span class="spinner spinner-sm" aria-hidden="true"></span>
                正在导入...
              {:else}
                <UploadSimpleIcon size={18} />
                导入 {writable} 名学生
              {/if}
            </button>
          {:else}
            <button type="button" class="button yes" onclick={() => void requestClose()}>完成</button>
          {/if}
        {/if}
      </div>
    </footer>
  </section>
{/if}

<style>
  /* 页内工作区：与页面同色，没有遮罩、没有阴影 —— 它不是卡片，是这一页的另一副面孔 */
  .workspace {
    position: absolute;
    inset: 0;
    z-index: var(--layer-dropdown);
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    background: var(--color-page);
  }

  /* 头部：返回 · 标题 · 步骤号 · 右对齐的上下文（文件名 / 将写入几条） */
  .ws-head {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    padding: var(--space-xs) var(--space-xs) var(--space-sm);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
  }

  .ws-title {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-bold);
    color: var(--text-color-primary);
    white-space: nowrap;
  }

  .ws-step {
    display: inline-flex;
    align-items: center;
    gap: var(--space-xs);
    font-size: var(--font-size-sm);
    color: var(--text-color-secondary);
    white-space: nowrap;
  }

  .ws-step-no {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--size-md);
    height: var(--size-md);
    border-radius: var(--radius-round);
    background: var(--color-primary);
    color: var(--color-page);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
    font-variant-numeric: tabular-nums;
  }

  .ws-meta {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    min-width: 0;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }

  .ws-count {
    flex: none;
    font-weight: var(--font-weight-medium);
    color: var(--text-color-primary);
    font-variant-numeric: tabular-nums;
  }

  .ws-file {
    min-width: 0;
    max-width: 18rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }

  /* 主体：永不滚动。滚动权交给每一步里「长且同质」的那张表，避免两条并排的滚动条 */
  .ws-body {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    min-height: 0;
    padding: var(--space-sm) var(--space-xs);
    overflow: hidden;
  }

  .ws-foot {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-sm) var(--space-xs) var(--space-xs);
    border-top: var(--border-size-xxs) solid var(--border-color-3);
  }

  .ws-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-xs);
  }

  /* 步骤一：居中的投放区。虚线是「这里可以放文件」的约定符号，不是卡片装饰 */
  .picker-wrap {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
  }

  .picker {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    width: min(30rem, 90%);
    min-height: 13rem;
    padding: var(--space-xl);
    border: var(--border-size-xs) dashed var(--border-color-5);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-color-secondary);
    font-family: inherit;
    cursor: pointer;
    transition:
      border-color var(--transition-duration-md) var(--transition-ease),
      background-color var(--transition-duration-md) var(--transition-ease);
  }

  .picker:hover:not(:disabled) {
    border-color: var(--color-primary);
    background: color-mix(in srgb, var(--color-primary) 4%, transparent);
  }

  .picker:disabled {
    cursor: progress;
  }

  .picker-icon {
    color: var(--color-primary);
  }

  .picker-title {
    font-size: var(--font-size-md);
    font-weight: var(--font-weight-medium);
    color: var(--text-color-primary);
  }

  .picker-hint {
    font-size: var(--font-size-xs);
  }

  .ws-section {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .ws-subhead {
    display: flex;
    align-items: center;
    gap: var(--space-sm);
    flex-wrap: wrap;
    font-size: var(--font-size-xs);
    color: var(--text-color-secondary);
  }

  /* 工作表选择器：仅多表文件出现 */
  .sheet-select {
    max-width: 16rem;
    padding: var(--space-xxs) var(--space-xs);
    font-size: var(--font-size-xs);
    cursor: pointer;
  }

  /* 步骤三：清单表 + 决策栏。两栏各自滚动，边界清楚，不存在嵌套 */
  .plan-layout {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: var(--space-md);
  }

  .plan-main {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-xs);
  }

  .plan-rail {
    flex: none;
    width: 20rem;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
    overflow-y: auto;
  }

  /* 加载态 */
  .loading-box {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-sm);
    min-height: var(--size-xl);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    color: var(--text-color-secondary);
    font-size: var(--font-size-sm);
  }

  .spinner {
    display: inline-block;
    width: var(--size-md);
    height: var(--size-md);
    border: var(--border-size-sm) solid color-mix(in srgb, var(--color-primary) 25%, transparent);
    border-top-color: var(--color-primary);
    border-radius: var(--radius-round);
    animation: spin 0.8s linear infinite;
  }

  .spinner-sm {
    width: var(--size-sm);
    height: var(--size-sm);
    border-width: var(--border-size-xxs);
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* 阻断提示：不复用 .state，那个是整块空态，这里只需要一行 */
  .notice {
    display: flex;
    align-items: flex-start;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-sm);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    color: var(--text-color-secondary);
  }

  /* 结果消息：按类型着色，且不参与压缩 */
  .alert {
    flex: none;
    display: flex;
    align-items: flex-start;
    gap: var(--space-xs);
    padding: var(--space-sm) var(--space-md);
    border: var(--border-size-xxs) solid transparent;
    border-radius: var(--radius-sm);
    font-size: var(--font-size-sm);
    text-align: left;
  }

  .alert-success {
    border-color: color-mix(in srgb, var(--color-success) 45%, transparent);
    background: color-mix(in srgb, var(--color-success) 8%, transparent);
    color: var(--text-color-primary);
  }

  .alert-error {
    border-color: color-mix(in srgb, var(--color-error) 45%, transparent);
    background: color-mix(in srgb, var(--color-error) 8%, transparent);
    color: var(--text-color-primary);
  }

  .alert-warning {
    border-color: color-mix(in srgb, var(--color-warn) 50%, transparent);
    background: color-mix(in srgb, var(--color-warn) 10%, transparent);
    color: var(--text-color-primary);
  }

  .alert-info {
    border-color: color-mix(in srgb, var(--color-info) 45%, transparent);
    background: color-mix(in srgb, var(--color-info) 8%, transparent);
    color: var(--text-color-primary);
  }
</style>
