import type {RollcallRecord} from "$types";
import {RecordCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

class RecordStore {
  #records = $state<RollcallRecord[]>([]);
  #boundaryPoint = $state<bigint>(0n);
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  get records() {
    return this.#records;
  }

  get boundaryPoint() {
    return this.#boundaryPoint;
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
      this.#records = await RecordCommand.list();
      this.#loadedOnce = true;

      if (this.#boundaryPoint != 0n) return;
      let maxId = 0n;
      for (const record of this.#records) {
        if (maxId < record.id) {
          maxId = record.id;
        }
      }
      this.#boundaryPoint = maxId;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  /** `id` 允许 number：i64 的 TS 投影是 bigint，但经 JSON 到达的一直是 number（导航载荷也是） */
  get(id: bigint | number) {
    let find = this.#records.find((value) => value.id == id);
    return find ? find : null;
  }

  upsert(record: RollcallRecord) {
    const index = this.#records.findIndex((s) => s.id == record.id);
    if (index >= 0) {
      this.#records = [...this.#records.slice(0, index), record, ...this.#records.slice(index + 1)];
    } else {
      this.#records = [record, ...this.#records];
    }
  }

  remove(ids: bigint[]) {
    this.#records = this.#records.filter((s) => !ids.includes(s.id));
  }
}

export const recordStore = new RecordStore();
