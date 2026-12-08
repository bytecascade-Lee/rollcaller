<script lang="ts">
  import {studentStore} from "$stores/studentStore.svelte.js";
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
    CheckCircleIcon,
    CheckIcon,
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

  /** 请求关闭：地址回退到父级（关闭是导航，不是本地状态）；`close()` 只留给注册表执行真正的隐藏 */
  function requestClose() {
    appNavigate.leave(AppEntry.importStudent);
  }

  let isPreviewing = $state(false);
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
  let autoCloseTimer: ReturnType<typeof setTimeout> | undefined;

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

  function clearAutoClose() {
    if (autoCloseTimer !== undefined) {
      clearTimeout(autoCloseTimer);
      autoCloseTimer = undefined;
    }
  }

  function emptyChoices(): ImportChoices {
    return {overwrite: {}, adopt: {}};
  }

  function resetState() {
    clearAutoClose();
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
    clearAutoClose();
    isVisible = false;
    resetState();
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

  /** 步骤一「下一步」：若尚未预览（如重新选择失败后）则先预览，再进入步骤二 */
  async function goStep2() {
    if (!filePath) return;
    if (previewData === null) {
      await preview();
    }
    if (previewData) step = 2;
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
      // 导入成功后延时 3s 自动关闭，让用户看到成功消息
      clearAutoClose();
      autoCloseTimer = setTimeout(requestClose, 3000);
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
</script>

{#if isVisible}
  <div class="overlay">
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div class="dialog wide" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" aria-label="导入学生">
      <h3 class="title">导入学生</h3>

      <!-- 步骤引导 -->
      <ol class="stepper">
        <li class="step" class:done={step > 1} class:active={step === 1}>
          <span class="step-badge">
            {#if step > 1}<CheckIcon size={13} />{:else}1{/if}
          </span>
          <span class="step-label">选择文件</span>
        </li>
        <li class="step-line" aria-hidden="true"></li>
        <li class="step" class:done={step > 2} class:active={step === 2}>
          <span class="step-badge">
            {#if step > 2}<CheckIcon size={13} />{:else}2{/if}
          </span>
          <span class="step-label">配置表头行数及列映射</span>
        </li>
        <li class="step-line" aria-hidden="true"></li>
        <li class="step" class:done={importSucceeded} class:active={step === 3}>
          <span class="step-badge">
            {#if importSucceeded}<CheckIcon size={13} />{:else}3{/if}
          </span>
          <span class="step-label">确认并导入</span>
        </li>
      </ol>

      <div class="dialog-body">
        <!-- 步骤 1：选择文件 -->
        {#if step === 1}
          <section class="step-section">
            <div class="section-head">
              <span class="section-no">1</span>
              <span class="section-title">选择文件</span>
            </div>
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div>
              <div class="card" onclick={chooseFile}>
                <FileXlsIcon size="36" class="file-picker-icon" />
                <span class="text-content" title={filePath}>{filePath ? fileName : "选择Excel文件"}</span>
              </div>
            </div>
          </section>
        {:else if step === 2}
          <!-- 步骤 2：预览 + 列映射 -->
          <section class="step-section">
            <div class="section-head">
              <span class="section-no">2</span>
              <span class="section-title">预览与列映射</span>
              <!-- 多工作表时才出现；切换后只换数据源，不重新读文件 -->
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
                <span class="section-hint">在第一列拖动箭头忽略表头；<br />在表头下拉选择「学号 / 姓名」列</span>
              {/if}
            </div>

            {#if isPreviewing}
              <div class="loading-box">
                <span class="spinner" aria-hidden="true"></span>
                <span>正在读取文件…</span>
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
                <WarningCircleIcon size="18" />
                <span class="text-subtitle error">预览失败，请重新选择文件</span>
              </div>
            {/if}
          </section>
        {:else}
          <!-- 步骤 3：确认清单并导入 -->
          <section class="step-section">
            <div class="section-head">
              <span class="section-no">3</span>
              <span class="section-title">确认导入清单</span>
              {#if isPlanning}
                <span class="section-hint">正在生成清单…</span>
              {:else if planState}
                <span class="section-hint">
                  将写入 {writable} 条{planBlocked
                    ? ` · ${pendingCount(planState) + blockedCount(planState)} 条待处理`
                    : ""}
                </span>
              {/if}
            </div>

            {#if isPlanning}
              <div class="loading-box">
                <span class="spinner" aria-hidden="true"></span>
                <span>正在生成清单…</span>
              </div>
            {:else if planState === null}
              <div class="state">
                <WarningCircleIcon size="18" />
                <span class="text-subtitle error">清单生成失败，请返回上一步重试</span>
              </div>
            {:else}
              <ConflictPanel
                plan={planState}
                {choices}
                disabled={isPlanning || isImporting}
                onOverwrite={chooseOverwrite}
                onOverwriteAll={chooseOverwriteAll}
                onAdopt={chooseAdopt}
                onGiveUp={giveUp}
              />
              <PlanTable plan={planState} />
              {#if blockedCount(planState) > 0}
                <div class="notice">
                  <InfoIcon size={16} />
                  <span class="text-subtitle">
                    另有 {blockedCount(planState)} 行只能在 Excel 或学生管理里处理（已在清单中标红）
                  </span>
                </div>
              {/if}
            {/if}
          </section>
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
              <CheckCircleIcon size="18" />
            {:else if message.type == Result.Error}
              <XCircleIcon size="18" />
            {:else if message.type == Result.Warning}
              <WarningCircleIcon size="18" />
            {:else}
              <InfoIcon size="18" />
            {/if}
            <span>{message.content}</span>
          </div>
        {/if}
      </div>

      <div class="button-group">
        <!-- 场景一：帮助按钮指向「批量导入 → 导入步骤」，跨窗口由路由自己转发 -->
        <button
          class="icon-button help-button"
          type="button"
          aria-label="查看帮助"
          title="查看帮助"
          onclick={() => nav.go({route: HelpRoute.batchImportImportSteps})}
        >
          <QuestionIcon size="18" />
        </button>
        <button type="button" class="button" onclick={requestClose} disabled={isImporting}>关闭 </button>
        {#if step > 1}
          <button
            type="button"
            class="button"
            onclick={() => (step = step === 3 ? 2 : 1)}
            disabled={isImporting || isPlanning}
          >
            上一步
          </button>
        {/if}
        {#if step === 1}
          <button type="button" class="button yes" onclick={goStep2} disabled={!filePath || isPreviewing}>
            {#if isPreviewing}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
            {/if}
            下一步
          </button>
        {:else if step === 2}
          <button type="button" class="button yes" onclick={goPlan} disabled={!configValid || isPlanning}>
            {#if isPlanning}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
            {/if}
            生成导入清单
          </button>
        {:else}
          <button
            type="button"
            class="button yes"
            onclick={runImport}
            disabled={!configValid || isImporting || isPlanning || planState === null || planBlocked}
          >
            {#if isImporting}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
              正在导入…
            {:else}
              <UploadSimpleIcon size={18} />
              {#if planState === null || planBlocked}
                导入学生
              {:else if writable > 0}
                导入 {writable} 名学生
              {:else}
                完成
              {/if}
            {/if}
          </button>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  /* 帮助按钮：margin-right:auto 顶到按钮组最左侧，align-self 防止被 flex 拉伸（它是固定方形图标按钮） */
  .help-button {
    margin-right: auto;
    align-self: center;
  }

  /* 步骤引导 */
  .stepper {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    list-style: none;
    margin: 0;
    padding: 0 0 var(--space-xs);
    border-bottom: var(--border-size-xxs) solid var(--border-color-3);
  }

  .step {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    flex-shrink: 0;
  }

  .step-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--size-md);
    height: var(--size-md);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-round);
    background: var(--color-page);
    color: var(--text-color-secondary);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
    transition:
      background-color var(--transition-duration-fast) var(--transition-ease),
      color var(--transition-duration-fast) var(--transition-ease),
      border-color var(--transition-duration-fast) var(--transition-ease);
  }

  .step-label {
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-medium);
    color: var(--text-color-secondary);
    transition: color var(--transition-duration-fast) var(--transition-ease);
  }

  .step.done .step-badge {
    border-color: var(--color-primary);
    background: color-mix(in srgb, var(--color-primary) 12%, transparent);
    color: var(--color-primary);
  }

  .step.done .step-label {
    color: var(--color-primary);
  }

  .step.active .step-badge {
    border-color: var(--color-primary);
    background: var(--color-primary);
    color: var(--color-page);
  }

  .step.active .step-label {
    color: var(--text-color-primary);
  }

  .step-line {
    flex: 1;
    min-width: var(--size-md);
    height: var(--border-size-xxs);
    background: var(--border-color-3);
  }

  .dialog-body {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: var(--space-lg);
    /* 内边距归 .dialog：分区不再各加一层，否则左右会叠成双倍留白 */
    padding: 0;
  }

  /* 区块标题 */
  .step-section {
    display: flex;
    flex-direction: column;
    gap: var(--space-sm);
  }

  .section-head {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    flex-wrap: wrap;
  }

  .section-no {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--size-sm);
    height: var(--size-sm);
    border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--color-primary) 12%, transparent);
    color: var(--color-primary);
    font-size: var(--font-size-xs);
    font-weight: var(--font-weight-bold);
  }

  .section-title {
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-bold);
    color: var(--text-color-primary);
  }

  .section-hint {
    margin-left: auto;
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

  /* 加载态 */
  .loading-box {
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

  /* 清单下方的补充提示：不复用 .state，那个是整块空态，这里只需要一行 */
  .notice {
    display: flex;
    align-items: center;
    gap: var(--space-xs);
    padding: var(--space-xs) var(--space-sm);
    border: var(--border-size-xxs) solid var(--border-color-3);
    border-radius: var(--radius-sm);
    color: var(--text-color-secondary);
  }

  /* 结果消息：按类型着色 */
  .alert {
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
