import {AttendanceStatusCommand} from "$commands";
import type {AttendanceStatus} from "$types";
import {messageStore} from "./messageStore.svelte";

class AttendanceStatusStore {
  #statuses = $state<Map<number, AttendanceStatus>>(new Map());
  /** 可手动选择的状态：排除兜底 0 与已软删除项 */
  #validStatusIds = $derived(
    Array.from(this.#statuses.values())
      .filter((status) => Number(status.id) !== 0 && !status.is_deleted)
      .map((status) => Number(status.id))
      .sort((a, b) => a - b),
  );
  #isLoading = $state<boolean>(false);
  fallback: AttendanceStatus = {
    id: 0n,
    name: "FALLBACK",
    color: "#333333",
    is_deleted: 0,
    created_at: "",
    deleted_at: null,
  };

  get validStatusIds() {
    return this.#validStatusIds;
  }

  /** 含已删除状态：基础数据页要能恢复，历史徽标也要能解析旧名字 */
  get all() {
    return Array.from(this.#statuses.values())
      .filter((status) => Number(status.id) !== 0)
      .sort((a, b) => a.is_deleted - b.is_deleted || Number(a.id) - Number(b.id));
  }

  upsert(status: AttendanceStatus) {
    const next = new Map(this.#statuses);
    next.set(Number(status.id), status);
    this.#statuses = next;
  }

  attendanceStatus(id: number) {
    let status = this.#statuses.get(id);
    return status ? status : this.fallback;
  }

  isLoading() {
    return this.#isLoading;
  }

  async load() {
    this.#isLoading = true;
    try {
      this.#statuses = await AttendanceStatusCommand.list();
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  nextStatus(id: number) {
    if (id === 0 || this.#validStatusIds.length === 0) {
      return this.attendanceStatus(1);
    }
    const currentIndex = this.#validStatusIds.findIndex((n) => n == id);
    if (currentIndex === -1) {
      return this.attendanceStatus(this.#validStatusIds[0]);
    }
    const nextIndex = (currentIndex + 1) % this.#validStatusIds.length;
    return this.attendanceStatus(this.#validStatusIds[nextIndex]);
  }
}

export const attendanceStatusStore = new AttendanceStatusStore();
