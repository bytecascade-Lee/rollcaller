import type {StudentsTagsTable} from "$types/StudentsTagsTable";
import {TagCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

/** studentId -> tagId 集合 */
type Edges = Map<number, Set<number>>;

/** 未打标签的学生共享这一个空集合，不必每人分一个 Set */
const NO_TAGS: ReadonlySet<number> = new Set();

function index(rows: StudentsTagsTable[]): Edges {
  const edges: Edges = new Map();
  for (const row of rows) {
    const studentId = Number(row.student_id);
    const tagId = Number(row.tag_id);
    const tags = edges.get(studentId);
    if (tags) tags.add(tagId);
    else edges.set(studentId, new Set([tagId]));
  }
  return edges;
}

class StudentTagStore {
  #edges = $state<Edges>(new Map());
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  get isLoading() {
    return this.#isLoading;
  }

  get loadedOnce() {
    return this.#loadedOnce;
  }

  /**
   * 全量拉一次边
   */
  async load() {
    this.#isLoading = true;
    try {
      this.#edges = index(await TagCommand.listEdges());
      this.#loadedOnce = true;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  /** 某学生的标签集合 */
  of(id: bigint | number) {
    return this.#edges.get(Number(id)) ?? NO_TAGS;
  }

  idsOf(id: bigint | number) {
    return [...this.of(id)];
  }

  /**
   * 给一批学生加 / 去一批标签
   */
  async apply(
    ids: readonly (bigint | number)[],
    add: readonly (bigint | number)[],
    remove: readonly (bigint | number)[],
  ) {
    const students = ids.map(Number);
    if (students.length === 0) return;

    const rows = await TagCommand.applyEdges(students, add.map(Number), remove.map(Number));
    const next = new Map(this.#edges);
    for (const studentId of students) next.set(studentId, new Set());
    for (const row of rows) {
      const studentId = Number(row.student_id);
      const tags = next.get(studentId) ?? new Set<number>();
      tags.add(Number(row.tag_id));
      next.set(studentId, tags);
    }
    this.#edges = next;
  }

  forgetTag(tagId: bigint | number) {
    const target = Number(tagId);
    const next = new Map<number, Set<number>>();
    for (const [studentId, tags] of this.#edges) {
      if (!tags.has(target)) {
        next.set(studentId, tags);
        continue;
      }
      const rest = new Set(tags);
      rest.delete(target);
      if (rest.size > 0) next.set(studentId, rest);
    }
    this.#edges = next;
  }
}

export const studentTagStore = new StudentTagStore();
