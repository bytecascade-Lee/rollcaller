import type {StudentTable} from "$types/StudentTable";
import {StudentCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

class StudentStore {
  #students = $state<StudentTable[]>([]);
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  get students() {
    return this.#students;
  }

  get isLoading() {
    return this.#isLoading;
  }

  /** 成功加载过至少一次：列表据此区分"首次加载"与"后台刷新" */
  get loadedOnce() {
    return this.#loadedOnce;
  }

  async load() {
    this.#isLoading = true;
    try {
      this.#students = await StudentCommand.list();
      this.#loadedOnce = true;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  /** `id` 允许 number：i64 的 TS 投影是 bigint，但经 JSON 到达的一直是 number（导航载荷也是） */
  get(id: bigint | number) {
    let find = this.#students.find((value) => value.id == id);
    return find ? find : null;
  }

  upsert(student: StudentTable) {
    const index = this.#students.findIndex((s) => s.id === student.id);
    if (index >= 0) {
      this.#students = [...this.#students.slice(0, index), student, ...this.#students.slice(index + 1)];
    } else {
      this.#students = [...this.#students, student];
    }
  }

  remove(ids: bigint[]) {
    this.#students = this.#students.filter((s) => !ids.includes(s.id));
  }
}

export const studentStore = new StudentStore();
