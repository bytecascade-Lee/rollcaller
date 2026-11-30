/**
 * 一条需要用户确认的提示。
 *
 * 这不是通知模块：没有队列、没有自动消失、没有 toast 形态，
 * 只是把原来 `alert()` 的十个调用点挪进 `.dialog` 样式的模态里 ——
 * 原生 `alert` 会连窗口一起冻结，样式也跟应用无关。
 */
class MessageStore {
  #text = $state<string | null>(null);

  /** null = 没有提示；空串也算有提示（`alert("")` 的语义） */
  get text() {
    return this.#text;
  }

  show(text: unknown) {
    this.#text = String(text);
  }

  close() {
    this.#text = null;
  }
}

export const messageStore = new MessageStore();
