import type {ClassTable} from "$types/ClassTable";
import {ClassCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

/**
 * 默认班级的主键
 */
export const DEFAULT_CLASS_ID = 0n;

/** 默认班级的展示名 */
const DEFAULT_CLASS_DISPLAY = "默认班级";

class ClassStore {
  #classes = $state<ClassTable[]>([]);
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  /** 全量，含归档：默认班级在最前、归档的在最后（后端排序） */
  get classes() {
    return this.#classes;
  }

  /** 可选进学生、可进点名范围的班级 */
  get active() {
    return this.#classes.filter((row) => row.is_archived === 0);
  }

  /** 已归档班级：只出现在恢复弹窗里 */
  get archived() {
    return this.#classes.filter((row) => row.is_archived === 1);
  }

  get isLoading() {
    return this.#isLoading;
  }

  get loadedOnce() {
    return this.#loadedOnce;
  }

  async load() {
    this.#isLoading = true;
    try {
      this.#classes = await ClassCommand.list();
      this.#loadedOnce = true;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  get(id: bigint | number) {
    const find = this.#classes.find((value) => value.id == id);
    return find ? find : null;
  }

  displayName(row: ClassTable) {
    return row.id == DEFAULT_CLASS_ID ? DEFAULT_CLASS_DISPLAY : row.name;
  }

  name(id: bigint | number) {
    const row = this.get(id);
    return row ? this.displayName(row) : "";
  }

  color(id: bigint | number) {
    return this.get(id)?.color ?? "#868e96";
  }

  upsert(row: ClassTable) {
    const index = this.#classes.findIndex((value) => value.id == row.id);
    const next =
      index >= 0 ? [...this.#classes.slice(0, index), row, ...this.#classes.slice(index + 1)] : [...this.#classes, row];
    this.#classes = next.sort((a, b) => a.is_archived - b.is_archived || Number(a.id) - Number(b.id));
  }

  remove(id: bigint | number) {
    this.#classes = this.#classes.filter((value) => value.id != id);
  }
}

export const classStore = new ClassStore();
