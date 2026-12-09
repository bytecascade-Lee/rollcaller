type PromptLabels = {confirm?: string; cancel?: string};

class MessageStore {
  #text = $state<string | null>(null);
  #prompt = $state<{text: string; confirm: string; cancel: string} | null>(null);
  #answer: ((ok: boolean) => void) | null = null;

  get text() {
    return this.#text;
  }

  get prompt() {
    return this.#prompt;
  }

  get isOpen() {
    return this.#text !== null || this.#prompt !== null;
  }

  show(text: unknown) {
    this.#text = String(text);
  }

  confirm(text: string, labels: PromptLabels = {}): Promise<boolean> {
    this.#answer?.(false);
    this.#text = null;
    this.#prompt = {text, confirm: labels.confirm ?? "确定", cancel: labels.cancel ?? "取消"};
    return new Promise<boolean>((resolve) => {
      this.#answer = resolve;
    });
  }

  answer(ok: boolean) {
    const resolve = this.#answer;
    this.#answer = null;
    this.#prompt = null;
    resolve?.(ok);
  }

  close() {
    this.#text = null;
  }
}

export const messageStore = new MessageStore();
