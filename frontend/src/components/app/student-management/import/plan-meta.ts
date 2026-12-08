import type {ImportPlan, PlanRow, RowAction} from "$types";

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
  Overwrite: {label: "覆写", tone: "write", blocking: false},
  Skip: {label: "跳过", tone: "skip", blocking: false},
  Retain: {label: "保留", tone: "skip", blocking: false},
  Duplicate: {label: "重复", tone: "skip", blocking: false},
  Rejected: {label: "未采纳", tone: "skip", blocking: false},
  Decide: {label: "待决定", tone: "hold", blocking: true},
  Divergent: {label: "姓名分歧", tone: "hold", blocking: true},
  Conflict: {label: "冲突", tone: "block", blocking: true},
  Invalid: {label: "学号为空", tone: "block", blocking: true},
};

/** 摘要与排序的固定顺序：先写后跳，最后才是要人管的 */
const ACTION_ORDER: RowAction[] = [
  "Insert",
  "Restore",
  "Overwrite",
  "Skip",
  "Retain",
  "Duplicate",
  "Rejected",
  "Decide",
  "Divergent",
  "Conflict",
  "Invalid",
];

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

/** 只能离开本页处理的行数（冲突 / 学号为空） */
export function blockedCount(plan: ImportPlan): number {
  return plan.rows.filter((row) => ROW_ACTION_META[row.action].tone === "block").length;
}

/** 还需要在本页拍板的行数 */
export function pendingCount(plan: ImportPlan): number {
  return plan.rows.filter((row) => ROW_ACTION_META[row.action].tone === "hold").length;
}

/** 摘要条目：只保留出现过的处置，按固定顺序 */
export function summarize(plan: ImportPlan): {action: RowAction; label: string; tone: ActionTone; count: number}[] {
  const counts = new Map<RowAction, number>();
  for (const row of plan.rows) {
    counts.set(row.action, (counts.get(row.action) ?? 0) + 1);
  }
  return ACTION_ORDER.filter((action) => counts.has(action)).map((action) => ({
    action,
    label: ROW_ACTION_META[action].label,
    tone: ROW_ACTION_META[action].tone,
    count: counts.get(action) ?? 0,
  }));
}

/** 一行右侧的补充说明：库里原来是谁、和哪一行撞了 */
export function rowNote(row: PlanRow): string {
  switch (row.action) {
    case "Insert":
      return "";
    case "Skip":
      return row.existing === null ? "" : `本地已存在「${row.existing.name}」`;
    case "Restore":
      return row.existing === null ? "" : `本地原有「${row.existing.name}」，但已删除`;
    case "Overwrite":
      return row.existing === null ? "" : `「${row.existing.name}」将被改为「${row.name}」`;
    case "Retain":
      return row.existing === null ? "" : `保留本地原有「${row.existing.name}」`;
    case "Decide":
      return row.existing === null ? "" : `本地原有「${row.existing.name}」，但已删除，姓名不同`;
    case "Conflict":
      return row.existing === null ? "" : `该学号已被「${row.existing.name}」占用`;
    case "Duplicate":
      return row.duplicate_of === null ? "" : `与第 ${row.duplicate_of} 行重复，已合并`;
    case "Rejected":
      return row.duplicate_of === null ? "" : `已采纳第 ${row.duplicate_of} 行的姓名`;
    case "Divergent":
      return "同一学号出现多个姓名";
    case "Invalid":
      return "学号为空，需回 Excel 补全";
  }
}
