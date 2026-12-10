import type {TagTable} from "$types/TagTable";
import {TagCommand} from "$commands";
import {messageStore} from "./messageStore.svelte";

class TagStore {
  #tags = $state<TagTable[]>([]);
  #isLoading = $state<boolean>(false);
  #loadedOnce = $state<boolean>(false);

  get tags() {
    return this.#tags;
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
      this.#tags = await TagCommand.list();
      this.#loadedOnce = true;
    } catch (e) {
      messageStore.show(e);
    } finally {
      this.#isLoading = false;
    }
  }

  get(id: bigint | number) {
    const find = this.#tags.find((value) => value.id == id);
    return find ? find : null;
  }

  name(id: bigint | number) {
    return this.get(id)?.name ?? "";
  }

  color(id: bigint | number) {
    return this.get(id)?.color ?? "#868e96";
  }

  upsert(row: TagTable) {
    const index = this.#tags.findIndex((value) => value.id == row.id);
    this.#tags =
      index >= 0 ? [...this.#tags.slice(0, index), row, ...this.#tags.slice(index + 1)] : [...this.#tags, row];
  }

  remove(id: bigint | number) {
    this.#tags = this.#tags.filter((value) => value.id != id);
  }
}

export const tagStore = new TagStore();
