import type {RosterEntry} from "$types/RosterEntry";
import type {RollcallScope} from "$types/RollcallScope";
import {RollcallCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";
import {scopeStore} from "./scopeStore.svelte";

/**
 * 点名名册
 *
 * 单一来源是后端 `rollcall_roster`：人数、动画名字、剩余人数都取它，
 * 前端不再本地 filter，避免两套规则漂移。
 */
class RosterStore {
  #entries = $state<RosterEntry[]>([]);
  #total = $state(0);
  #remaining = $state(0);
  #isLoading = $state(false);
  #loadedOnce = $state(false);
  /** 请求序号：连续切换范围时丢弃旧响应 */
  #seq = 0;

  get entries() {
    return this.#entries;
  }

  get total() {
    return this.#total;
  }

  /** 后端名册人数；页面沿用的旧名字 */
  get count() {
    return this.#total;
  }

  get remaining() {
    return this.#remaining;
  }

  get isLoading() {
    return this.#isLoading;
  }

  get loadedOnce() {
    return this.#loadedOnce;
  }

  async load(scope: RollcallScope = scopeStore.snapshot()) {
    const seq = ++this.#seq;
    this.#isLoading = true;
    try {
      const roster = await RollcallCommand.roster(scope);
      if (seq !== this.#seq) return;
      this.#entries = roster.entries;
      this.#total = roster.total;
      this.#remaining = roster.remaining;
      this.#loadedOnce = true;
    } catch (e) {
      if (seq === this.#seq) messageStore.show(e);
    } finally {
      if (seq === this.#seq) this.#isLoading = false;
    }
  }

  /** 首次使用前确保名册已就绪；失败会由 load 内部提示 */
  async ensureLoaded() {
    if (this.#loadedOnce) return;
    await this.load();
  }

  /** draw 已经返回最新剩余人数，不必再查一次 */
  applyRemaining(value: number) {
    this.#remaining = value;
  }
}

export const rosterStore = new RosterStore();
