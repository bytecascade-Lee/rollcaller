import type {ImportChoices, ImportPlan, PlanRow, RowAction} from "$types";

/**
 * 处置的展示元数据
 */
export type ActionTone = "write" | "skip" | "hold" | "block";

interface ActionMeta {
  /** 清单里显示的短标签 */
  label: string;
  /**
   * - `write`：会落库
   * - `skip`：不落库，但属于正常结果
   * - `hold`：等用户在本页拍板，拍完会变成别的处置
   * - `block`：只能离开本页处理
   */
  tone: ActionTone;
  /** 这一行是否让整批导入停下 */
  blocking: boolean;
}

export const ROW_ACTION_META: Record<RowAction, ActionMeta> = {
  Insert: {label: "新增", tone: "write", blocking: false},
  Restore: {label: "恢复", tone: "write", blocking: false},
  Overwrite: {label: "覆盖", tone: "write", blocking: false},
  Reclass: {label: "改班", tone: "write", blocking: false},
  Skip: {label: "跳过", tone: "skip", blocking: false},
  Retain: {label: "保留", tone: "skip", blocking: false},
  Duplicate: {label: "重复", tone: "skip", blocking: false},
  Rejected: {label: "未采纳", tone: "skip", blocking: false},
  Decide: {label: "待确认", tone: "hold", blocking: true},
  Divergent: {label: "姓名分歧", tone: "hold", blocking: true},
  Conflict: {label: "学号占用", tone: "block", blocking: true},
  Invalid: {label: "学号为空", tone: "block", blocking: true},
  ClassArchived: {label: "班级已归档", tone: "block", blocking: true},
};

/** 摘要与排序的固定顺序：先写后跳，最后才是要人管的 */
const ACTION_ORDER: RowAction[] = [
  "Insert",
  "Restore",
  "Overwrite",
  "Reclass",
  "Skip",
  "Retain",
  "Duplicate",
  "Rejected",
  "Decide",
  "Divergent",
  "Conflict",
  "Invalid",
  "ClassArchived",
];

/** 处置在清单里的固定次序：按处置排序时用它，别用标签的字典序 */
export function actionRank(action: RowAction): number {
  return ACTION_ORDER.indexOf(action);
}

/**
 * 计划是否还能直接导入
 *
 * 与后端 `ImportPlan::has_blockers` 同义。后端才是权威：这里判错只会拿到
 * `Blocked` 结果，不会写出半份名单。
 */
export function hasBlockers(plan: ImportPlan): boolean {
  return plan.name_conflicts.length > 0 || plan.rows.some((row) => ROW_ACTION_META[row.action].blocking);
}

/** 会被写入的行数 —— 导入按钮上那个数字 */
export function writableCount(plan: ImportPlan): number {
  return plan.rows.filter((row) => ROW_ACTION_META[row.action].tone === "write").length;
}

/** 只能在其它地方处理的行：学号已被占用、学号为空 */
export function fixRows(plan: ImportPlan): PlanRow[] {
  return plan.rows.filter((row) => ROW_ACTION_META[row.action].tone === "block");
}

/** 库中已删除、姓名不同的行：待决定的、已经决定过的都在这里，方便反悔 */
export function conflictRows(plan: ImportPlan): PlanRow[] {
  return plan.rows.filter((row) => row.action === "Decide" || row.action === "Overwrite" || row.action === "Retain");
}

/** 本次不会写入的行：跳过、重复、未采纳、保留原记录 */
export function skippedRows(plan: ImportPlan): PlanRow[] {
  const noWrite: RowAction[] = ["Skip", "Duplicate", "Rejected", "Retain"];
  return plan.rows.filter((row) => noWrite.includes(row.action));
}

/** 选项卡的固定顺序：先让人看到挡住整批的那一类，总览永远在最后 */
export const PLAN_TAB_ORDER = ["fix", "conflict", "names", "skipped", "overview"] as const;

export type PlanTab = (typeof PLAN_TAB_ORDER)[number];

export const PLAN_TAB_LABEL: Record<PlanTab, string> = {
  fix: "需先处理",
  conflict: "待确认冲突",
  names: "姓名分歧",
  skipped: "已跳过",
  overview: "总览",
};

export interface PlanTabStats {
  /** 还需要用户处理的条数；为 0 时这一页根本不该出现 */
  pending: number;
  /** 本次已经做出的决定条数 */
  done: number;
  /** 这一页列出的行数，只给「已跳过 / 总览」用 */
  rows: number;
  visible: boolean;
}

/**
 * 每一页还剩多少要处理、已经处理了多少
 *
 * 「问题条数」按件算：待确认冲突是一条记录，姓名分歧是一个学号，不是行数 ——
 * 用户要处理的是「一件事」，行数只写在组头里。
 *
 * `visible` 只看原始数据有没有这种情况，不看是否已经处理完：处理完的一页要留着
 * 供人反悔，真正决定它出不出现的是文件与库，而不是这一轮的决策进度。
 */
export function planTabs(plan: ImportPlan, choices: ImportChoices): Record<PlanTab, PlanTabStats> {
  const fix = fixRows(plan);
  const conflicts = conflictRows(plan);
  const pendingConflicts = conflicts.filter((row) => row.action === "Decide");
  const skipped = skippedRows(plan);
  // 已裁决的姓名分歧：选择里记过，但后端已经不再要求裁决这一组
  const adopted = Object.keys(choices.adopt).filter(
    (studentNo) => !plan.name_conflicts.some((conflict) => conflict.student_no === studentNo),
  );

  return {
    fix: {pending: fix.length, done: 0, rows: fix.length, visible: fix.length > 0},
    conflict: {
      pending: pendingConflicts.length,
      done: conflicts.length - pendingConflicts.length,
      rows: conflicts.length,
      visible: conflicts.length > 0,
    },
    names: {
      pending: plan.name_conflicts.length,
      done: adopted.length,
      rows: plan.name_conflicts.length + adopted.length,
      visible: plan.name_conflicts.length + adopted.length > 0,
    },
    skipped: {pending: 0, done: 0, rows: skipped.length, visible: skipped.length > 0},
    overview: {pending: 0, done: 0, rows: plan.rows.length, visible: true},
  };
}

/** 默认落点：第一个还有待处理的页；都处理完了就回总览慢慢看 */
export function defaultPlanTab(stats: Record<PlanTab, PlanTabStats>): PlanTab {
  return PLAN_TAB_ORDER.find((tab) => stats[tab].pending > 0) ?? "overview";
}

/** 底部按钮旁边那句「还有 N 处待处理」 */
export function todoCount(stats: Record<PlanTab, PlanTabStats>): number {
  return stats.fix.pending + stats.conflict.pending + stats.names.pending;
}

/** 摘要条目：只保留出现过的处置，按固定顺序 */
export function summarize(rows: PlanRow[]): {action: RowAction; label: string; tone: ActionTone; count: number}[] {
  const counts = new Map<RowAction, number>();
  for (const row of rows) {
    counts.set(row.action, (counts.get(row.action) ?? 0) + 1);
  }
  return ACTION_ORDER.filter((action) => counts.has(action)).map((action) => ({
    action,
    label: ROW_ACTION_META[action].label,
    tone: ROW_ACTION_META[action].tone,
    count: counts.get(action) ?? 0,
  }));
}

/** 班级列带来的额外说明 */
function classNote(row: PlanRow): string {
  if (!["Insert", "Restore", "Overwrite", "Reclass"].includes(row.action)) return "";

  switch (row.class_action) {
    case "Assign":
      return row.class_name === null ? "" : `班级：${row.class_name}`;
    case "Create":
      return row.class_name === null ? "" : `新建班级：${row.class_name}`;
    case "Default":
      return row.action === "Insert" ? "归入默认班级" : "";
    default:
      return "";
  }
}

/** 一行右侧的补充说明：库里原来是谁、和哪一行撞了 */
export function rowNote(row: PlanRow): string {
  let base = "";
  switch (row.action) {
    case "Insert":
      base = "";
      break;
    case "Reclass":
      base = row.class_name === null ? "班级变更" : `班级改为「${row.class_name}」`;
      break;
    case "Skip":
      base = row.existing === null ? "" : `本地已有「${row.existing.name}」`;
      break;
    case "Restore":
      base = row.existing === null ? "" : `本地原有「${row.existing.name}」，已删除，将恢复`;
      break;
    case "Overwrite":
      base = row.existing === null ? "" : `「${row.existing.name}」改为「${row.name}」`;
      break;
    case "Retain":
      base = row.existing === null ? "" : `保留「${row.existing.name}」，仍为已删除`;
      break;
    case "Decide":
      base = row.existing === null ? "" : `本地原有「${row.existing.name}」，已删除`;
      break;
    case "Conflict":
      base = row.existing === null ? "学号已被占用" : `学号已属于「${row.existing.name}」`;
      break;
    case "Duplicate":
      base = row.duplicate_of === null ? "" : `与第 ${row.duplicate_of} 行重复`;
      break;
    case "Rejected":
      base = row.duplicate_of === null ? "" : `没采用，按第 ${row.duplicate_of} 行的姓名`;
      break;
    case "Divergent":
      base = "同一个学号有多个姓名";
      break;
    case "Invalid":
      base = "学号是空的，去 Excel 补上";
      break;
    case "ClassArchived":
      base = row.class_name === null ? "班级已归档" : `班级「${row.class_name}」已归档，不能分入`;
      break;
  }

  const extra = row.action === "Reclass" || row.action === "ClassArchived" ? "" : classNote(row);
  return [base, extra].filter(Boolean).join("；");
}
