import type {ClassTable} from "$types/ClassTable";
import type {TagTable} from "$types/TagTable";

/**
 * 标签的匹配方式
 *
 * `all` = 命中全部所选标签（AND）
 */
export type TagMatch = "all";

const STORAGE_KEY = "rollcaller.scope";

type ScopeState = {
  /** 空数组 = 全部班级 */
  classIds: number[];
  tagIds: number[];
  tagMatch: TagMatch;
};

const EMPTY_TAG_MATCH: TagMatch = "all";

function storage(): Storage | null {
  try {
    // vitest 的 node 环境没有 localStorage；隐私模式下访问也可能抛
    // [WARN]: 此处为什么需要 localStorage？
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

/** 形状校验 + 去重 + 升序 */
function parseIds(value: unknown): number[] | null {
  if (!Array.isArray(value)) return null;
  const out: number[] = [];
  for (const item of value) {
    if (typeof item !== "number" || !Number.isFinite(item)) return null;
    out.push(item);
  }
  return [...new Set(out)].sort((a, b) => a - b);
}

function parse(raw: string | null): ScopeState | null {
  if (raw === null) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed !== "object" || parsed === null) return null;
    const record = parsed as Record<string, unknown>;
    const classIds = parseIds(record.classIds);
    const tagIds = parseIds(record.tagIds);
    if (classIds === null || tagIds === null) return null;
    return {classIds, tagIds, tagMatch: EMPTY_TAG_MATCH};
  } catch {
    return null;
  }
}

/**
 * 全局范围
 */
class ScopeStore {
  #classIds = $state<number[]>([]);
  #tagIds = $state<number[]>([]);
  #tagMatch = $state<TagMatch>("all");

  constructor() {
    this.#restore();
  }

  get classIds(): readonly number[] {
    return this.#classIds;
  }

  get tagIds(): readonly number[] {
    return this.#tagIds;
  }

  get tagMatch(): TagMatch {
    return this.#tagMatch;
  }

  get isAllClasses() {
    return this.#classIds.length === 0;
  }

  get hasTags() {
    return this.#tagIds.length > 0;
  }

  get isActive() {
    return !this.isAllClasses || this.hasTags;
  }

  setClasses(value: readonly (bigint | number)[]) {
    this.#classIds = [...new Set(value.map(Number))].sort((a, b) => a - b);
    this.#commit();
  }

  toggleClass(id: bigint | number) {
    const target = Number(id);
    this.#classIds = this.#classIds.includes(target)
      ? this.#classIds.filter((value) => value !== target)
      : [...this.#classIds, target].sort((a, b) => a - b);
    this.#commit();
  }

  allClasses() {
    this.#classIds = [];
    this.#commit();
  }

  setTags(value: readonly (bigint | number)[]) {
    this.#tagIds = [...new Set(value.map(Number))].sort((a, b) => a - b);
    this.#commit();
  }

  toggleTag(id: bigint | number) {
    const target = Number(id);
    this.#tagIds = this.#tagIds.includes(target)
      ? this.#tagIds.filter((value) => value !== target)
      : [...this.#tagIds, target].sort((a, b) => a - b);
    this.#commit();
  }

  clearTags() {
    this.#tagIds = [];
    this.#commit();
  }

  reset() {
    this.#classIds = [];
    this.#tagIds = [];
    this.#tagMatch = EMPTY_TAG_MATCH;
    this.#commit();
  }

  matchesClass(id: bigint | number) {
    return this.#classIds.length === 0 || this.#classIds.includes(Number(id));
  }

  matchesTags(tags: ReadonlySet<number> | undefined) {
    if (this.#tagIds.length === 0) return true;
    if (tags === undefined) return false;
    // AND：命中数 = 标签数。与后端 `RollcallScope` 的判定保持同一语义
    return this.#tagIds.every((id) => tags.has(id));
  }

  ensureValid(classes: readonly ClassTable[], tags: readonly TagTable[]): boolean {
    const liveClasses = new Set(classes.filter((row) => row.is_archived === 0).map((row) => Number(row.id)));
    const liveTags = new Set(tags.map((row) => Number(row.id)));

    // 班级列表永不为空（默认班级在库里）；空数组只可能是加载失败，此时别把范围误判成失效
    const classIds = classes.length === 0 ? [...this.#classIds] : this.#classIds.filter((id) => liveClasses.has(id));
    const tagIds = this.#tagIds.filter((id) => liveTags.has(id));

    const changed = classIds.length !== this.#classIds.length || tagIds.length !== this.#tagIds.length;
    if (!changed) return false;

    this.#classIds = classIds;
    this.#tagIds = tagIds;
    this.#commit();
    return true;
  }

  #commit() {
    const target = storage();
    if (target === null) return;
    const state: ScopeState = {classIds: this.#classIds, tagIds: this.#tagIds, tagMatch: this.#tagMatch};
    try {
      target.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch {
      // 配额满 / 禁用存储时，范围退化成"本次会话有效"
    }
  }

  #restore() {
    const target = storage();
    if (target === null) return;
    let raw: string | null;
    try {
      raw = target.getItem(STORAGE_KEY);
    } catch {
      return;
    }
    const state = parse(raw);
    if (state === null) return;
    this.#classIds = state.classIds;
    this.#tagIds = state.tagIds;
    this.#tagMatch = state.tagMatch;
  }
}

export const scopeStore = new ScopeStore();
