/**
 * WebViewTtsService — 无状态的本地 TTS 播放器
 *
 * 职责单一：接收文本 → 播放 → 完成/失败。
 * 队列、调度、模式切换全部由 TtsController 管理。
 */
class WebViewTtsService {
  #synthesis = window.speechSynthesis;
  #voicesReady = $state(false);
  #voicesReadyPromise: Promise<void> | null = null;

  constructor() {
    this.#initVoices();
  }

  #initVoices() {
    this.#voicesReadyPromise = new Promise<void>((resolve) => {
      if (this.#synthesis.getVoices().length > 0) {
        this.#voicesReady = true;
        resolve();
        return;
      }
      const handler = () => {
        this.#voicesReady = true;
        resolve();
        this.#synthesis.removeEventListener("voiceschanged", handler);
      };
      this.#synthesis.addEventListener("voiceschanged", handler);
      setTimeout(() => {
        if (!this.#voicesReady) {
          // 超时后不再等 voiceschanged：无语音包 / 无头 WebView 下它永远不会来
          console.debug("[tts] 1s 内未收到 voiceschanged，按无语音列表继续");
          this.#voicesReady = true;
          resolve();
        }
      }, 1000);
    }).then(() => this.#reportVoices());
  }

  /** 语音表就绪后报一次：没有中文音色时播放不会报错，只会读得不像中文 */
  #reportVoices() {
    const voices = this.#synthesis.getVoices();
    if (voices.length === 0) {
      console.warn("[tts] 系统没有可用语音，SystemNative 模式将无声");
      return;
    }
    if (!voices.some((v) => v.lang.startsWith("zh"))) {
      console.warn("[tts] 语音列表里没有中文音色", `共 ${voices.length} 个`);
    }
  }

  #ensureVoicesReady() {
    return this.#voicesReadyPromise || Promise.resolve();
  }

  /**
   * 播放文本，返回 Promise —— onend resolve，onerror reject
   */
  play(text: string, options?: {lang?: string; rate?: number; pitch?: number}): Promise<void> {
    if (!text?.trim()) return Promise.resolve();

    return new Promise<void>((resolve, reject) => {
      this.#ensureVoicesReady().then(() => {
        const utterance = new SpeechSynthesisUtterance(text);

        utterance.lang = options?.lang || "zh-CN";
        utterance.rate = options?.rate || 1.0;
        utterance.pitch = options?.pitch || 1.0;

        const voices = this.#synthesis.getVoices();
        const zhVoice = voices.find((v) => v.lang.startsWith("zh"));
        if (zhVoice) utterance.voice = zhVoice;

        utterance.onend = () => {
          resolve();
        };

        utterance.onerror = (event) => {
          if (event.error === "canceled") {
            resolve(); // cancel 不算错误
            return;
          }
          reject(new Error(`TTS Error: ${event.error}`));
        };

        this.#synthesis.speak(utterance);
      });
    });
  }

  /** 立即停止当前播放（不触发 reject） */
  cancel() {
    this.#synthesis.cancel();
  }

  pause() {
    this.#synthesis.pause();
  }

  resume() {
    this.#synthesis.resume();
  }
}

export const tts = new WebViewTtsService();
