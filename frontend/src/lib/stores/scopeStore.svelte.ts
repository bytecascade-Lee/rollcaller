import type {ClassTable} from "$types/ClassTable";
import type {RollcallScope} from "$types/RollcallScope";
import type {TagTable} from "$types/TagTable";
import {IdUtils} from "$utils";
import {DEFAULT_CLASS_ID} from "./classStore.svelte";

const DEFAULT_ID = Number(DEFAULT_CLASS_ID);

/**
 * 全局范围
 *
 * 不做本地持久化：每次启动都从默认班级开始。班级列表至少保留一个班级，
 * 用户取消最后一个时回退默认班级，避免出现"谁都不在范围内"的空态。
 */
class ScopeStore {
  #classIds = $state<number[]>([DEFAULT_ID]);
  #tagIds = $state<number[]>([]);

  get classIds(): readonly number[] {
    return this.#classIds;
  }

  get tagIds(): readonly number[] {
    return this.#tagIds;
  }

  get hasTags() {
    return this.#tagIds.length > 0;
  }

  toggleClass(id: bigint | number) {
    const target = Number(id);
    if (this.#classIds.includes(target)) {
      const next = this.#classIds.filter((value) => value !== target);
      this.#classIds = next.length > 0 ? next : [DEFAULT_ID];
      return;
    }
    this.#classIds = [...this.#classIds, target].sort((a, b) => a - b);
  }

  toggleTag(id: bigint | number) {
    const target = Number(id);
    this.#tagIds = this.#tagIds.includes(target)
      ? this.#tagIds.filter((value) => value !== target)
      : [...this.#tagIds, target].sort((a, b) => a - b);
  }

  /** 提交给后端的只读快照：运行时仍是 number，但类型契约是 bigint */
  snapshot(): RollcallScope {
    return {
      class_ids: this.#classIds.map((id) => IdUtils.fromNumber(id)),
      tag_ids: this.#tagIds.map((id) => IdUtils.fromNumber(id)),
    };
  }

  matchesClass(id: bigint | number) {
    return this.#classIds.includes(Number(id));
  }

  /** 标签是 AND：命中全部所选标签才进候选池 */
  matchesTags(tags: ReadonlySet<number> | undefined) {
    if (this.#tagIds.length === 0) return true;
    if (tags === undefined) return false;
    return this.#tagIds.every((id) => tags.has(id));
  }

  ensureValid(classes: readonly ClassTable[], tags: readonly TagTable[]): boolean {
    // 班级加载失败时不要清空范围；默认班级在库里正常存在
    if (classes.length === 0) return false;

    const active = classes.filter((row) => row.is_archived === 0);
    const liveClasses = new Set(active.map((row) => Number(row.id)));
    const liveTags = new Set(tags.map((row) => Number(row.id)));

    const filtered = this.#classIds.filter((id) => liveClasses.has(id));
    const classIds =
      filtered.length > 0
        ? filtered
        : liveClasses.has(DEFAULT_ID)
          ? [DEFAULT_ID]
          : active.slice(0, 1).map((row) => Number(row.id));
    const tagIds = this.#tagIds.filter((id) => liveTags.has(id));

    const changed = classIds.join(",") !== this.#classIds.join(",") || tagIds.join(",") !== this.#tagIds.join(",");
    if (!changed) return false;

    this.#classIds = classIds;
    this.#tagIds = tagIds;
    return true;
  }
}

export const scopeStore = new ScopeStore();
