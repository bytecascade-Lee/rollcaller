import type {StudentTable} from "$types/StudentTable";
import {StudentCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

/**
 * 已删除学生：恢复弹窗的列表与工具栏计数徽标共用这一份数据
 */
class DeletedStudentStore {
  #students = $state<StudentTable[]>([]);
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  get students() {
    return this.#students;
  }

  get isLoading() {
    return this.#isLoading;
  }

  /** 成功加载过至少一次，弹窗据此区分"首次加载"与"复用已有数据" */
  get loadedOnce() {
    return this.#loadedOnce;
  }

  async load() {
    // 页面激活与弹窗 open 可能在同一拍各请求一次，别让它们打成两次 IPC
    if (this.#isLoading) return;
    this.#isLoading = true;
    try {
      this.#students = await StudentCommand.listDeleted();
      this.#loadedOnce = true;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  /** 恢复成功后本地摘除，免得再走一次 IPC —— 后端只回 `()`，没有回填的行可 upsert */
  remove(ids: bigint[]) {
    this.#students = this.#students.filter((s) => !ids.includes(s.id));
  }
}

export const deletedStudentStore = new DeletedStudentStore();
