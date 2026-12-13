import type {DrawRequest, RollcallRecord, RollcallScope} from "$types";
import {RollcallEvent, RollcallPhase} from "$types";
import {RollcallCommand} from "$commands";
import {rosterStore} from "$stores/rosterStore.svelte";
import {recordStore} from "$stores/recordStore.svelte";
import {scopeStore} from "$stores/scopeStore.svelte";
import {messageStore} from "$stores/messageStore.svelte";
import {IdUtils} from "$utils";
import {uuid} from "$utils/UuidUtils";
import {ttsController} from "$controllers/TtsController.svelte.js";

/** 名字滚动切换间隔（ms） */
const ROLL_INTERVAL = 120;
/** 连续点名时动画自动结束时长（ms） */
const ANIMATE_DURATION = 720;
/** 结果展示时长（ms） */
const SHOW_DURATION = 1200;

/**
 * 事件驱动下的点名状态机
 *
 * 选人、落库、已点计数都在后端 `rollcall_draw` 内完成；前端只负责动画、展示与
 * 批次编排。抽空时自动重置当前范围的已点名单后重抽一次（“全部点完自动开新一轮”）。
 *
 * 转换规则：
 * - Idle      + Start       → Animating    重置会话，启动滚动动画
 * - Animating + AnimateDone → Picking      停止动画，请求后端点名
 * - Animating + UserStop    → Picking      强制，设置 pendingStop
 * - Picking   + UserStop    →              忽略（选人+落库必须走完）
 * - Picking   + Picked      → Showing      展示名字，写入 recordStore
 * - Showing   + SaveSuccess →              更新 recordStore，completedTimes+1
 * - Showing   + SaveFailed  → Idle         撤销展示的名字，提示错误
 * - Showing   + ShowDone    → pendingStop  或已完成次数≥总次数 → Idle；否则 → Animating
 * - Showing   + UserStop    →              仅设置 pendingStop，不影响当前计时
 */
class RollcallEngine {
  phase = $state(RollcallPhase.Idle);
  currentName = $state<string | null>(null);
  totalTimes = $state(1);
  completedTimes = $state(0);
  allowRepetition = $state(false);

  /** 用户暂停标记：不打断当前事务，仅在自然中断点（ShowDone）生效 */
  #pendingStop = $state(false);
  /** 防止 ensureLoaded 期间连点「开始」 */
  #starting = false;
  #sessionId = $state("");
  #animTimer: ReturnType<typeof setTimeout> | null = null;
  #animTimeout: ReturnType<typeof setTimeout> | null = null;
  #savedRecord: RollcallRecord | null = null;

  isRolling = $derived(this.phase !== RollcallPhase.Idle);

  /** 更新点名次数（至少为 1） */
  updateTotalTimes(n: number) {
    const value = Math.floor(n);
    this.totalTimes = Number.isFinite(value) && value > 0 ? value : 1;
  }

  /** 开始点名 / 停止点名 */
  async toggle() {
    if (this.phase !== RollcallPhase.Idle) {
      this.#dispatch(RollcallEvent.UserStop);
      return;
    }
    if (this.#starting) return;
    this.#starting = true;
    try {
      await rosterStore.ensureLoaded();
    } finally {
      this.#starting = false;
    }
    if (this.phase !== RollcallPhase.Idle) return;
    if (rosterStore.count === 0) {
      messageStore.show("当前范围下没有可点名的学生，请先添加学生或调整范围");
      return;
    }
    // 重置会话
    this.#sessionId = uuid();
    this.completedTimes = 0;
    this.#pendingStop = false;
    this.currentName = null;
    console.info(
      "[rollcall] 会话开始",
      `session=${this.#sessionId}`,
      `轮数=${this.totalTimes}`,
      `允许重复=${this.allowRepetition}`,
      `候选=${rosterStore.count}`,
      `剩余=${rosterStore.remaining}`,
    );
    this.#dispatch(RollcallEvent.Start);
  }

  /** 手动重置当前范围的已点名单（点名设置浮层） */
  async resetCalled() {
    if (this.isRolling) return;
    try {
      await this.#resetCalled(scopeStore.snapshot(), true);
    } catch (e) {
      messageStore.show(e);
    }
  }

  #dispatch(event: RollcallEvent) {
    switch (this.phase) {
      case RollcallPhase.Idle:
        if (event === RollcallEvent.Start) {
          // 单次点名：等待用户点击停止；连续点名：动画自动推进
          this.#enterAnimating(this.totalTimes > 1);
        }
        break;

      case RollcallPhase.Animating:
        if (event === RollcallEvent.AnimateDone || event === RollcallEvent.UserStop) {
          if (event === RollcallEvent.UserStop) this.#pendingStop = true;
          this.#clearAnim();
          this.phase = RollcallPhase.Picking;
          void this.#runPicking();
        }
        break;

      case RollcallPhase.Picking:
        // 选人 + 存库事务进行中，UserStop 忽略
        break;

      case RollcallPhase.Showing:
        if (event === RollcallEvent.SaveSuccess) {
          if (this.#savedRecord) recordStore.upsert(this.#savedRecord);
          this.completedTimes++;
          setTimeout(() => this.#dispatch(RollcallEvent.ShowDone), SHOW_DURATION);
        } else if (event === RollcallEvent.SaveFailed) {
          this.#undoShow();
        } else if (event === RollcallEvent.UserStop) {
          this.#pendingStop = true;
        } else if (event === RollcallEvent.ShowDone) {
          if (this.#pendingStop || this.completedTimes >= this.totalTimes) {
            this.#pendingStop = false;
            this.phase = RollcallPhase.Idle;
          } else {
            // 连续点名：进入下一轮动画
            this.#enterAnimating(true);
          }
        }
        break;
    }
  }

  #enterAnimating(autoAdvance: boolean) {
    this.phase = RollcallPhase.Animating;
    this.currentName = null;
    this.#animTimer = setInterval(() => {
      const roster = rosterStore.entries;
      if (roster.length > 0) {
        const idx = Math.floor(Math.random() * roster.length);
        this.currentName = roster[idx].name;
      }
    }, ROLL_INTERVAL);
    if (autoAdvance) {
      this.#animTimeout = setTimeout(() => this.#dispatch(RollcallEvent.AnimateDone), ANIMATE_DURATION);
    }
  }

  #clearAnim() {
    if (this.#animTimer) {
      clearInterval(this.#animTimer);
      this.#animTimer = null;
    }
    if (this.#animTimeout) {
      clearTimeout(this.#animTimeout);
      this.#animTimeout = null;
    }
  }

  /** Picking：请求后端选人 + 落库，成功后才进入展示 */
  async #runPicking() {
    try {
      // 同一批次的 draw 与自动重置必须用同一份范围快照
      const scope = scopeStore.snapshot();
      const request: DrawRequest = {
        scope: scope,
        session_id: this.#sessionId,
        allow_repetition: this.allowRepetition,
        // 2 = 出勤；当前页面不暴露状态选择。IdUtils 让运行时保持 number，避免 JSON 序列化 BigInt
        attendance_status: IdUtils.fromNumber(2),
      };
      let outcome = await RollcallCommand.draw(request);

      // 全部点完：自动开新一轮（只重抽一次，避免数据异常时死循环）
      if (outcome.type === "Exhausted") {
        console.info("[rollcall] 当前范围已抽空，自动重置已点名单");
        await this.#resetCalled(scope, false);
        outcome = await RollcallCommand.draw(request);
      }

      if (outcome.type === "Empty") {
        this.#stopWithoutRecord("当前范围下没有可点的学生，请先调整范围或添加学生");
        return;
      }
      if (outcome.type === "Exhausted") {
        this.#stopWithoutRecord("当前范围内的学生已全部点过，请稍后再试");
        return;
      }

      const record = outcome.data.record;
      this.#savedRecord = record;
      // Picked → Showing：展示学生名字；SaveSuccess 再写 recordStore
      this.phase = RollcallPhase.Showing;
      this.currentName = record.name;
      rosterStore.applyRemaining(outcome.data.remaining);
      this.#dispatch(RollcallEvent.SaveSuccess);
      console.debug("[rollcall] 本轮完成", `${this.completedTimes}/${this.totalTimes}`, record.name);
      ttsController.speak(record.name);
    } catch (e) {
      // 请求或落库失败：撤销展示的名字，重置状态
      this.#savedRecord = null;
      this.#dispatch(RollcallEvent.SaveFailed);
      messageStore.show("点名失败：" + e);
    }
  }

  async #resetCalled(scope: RollcallScope, notify: boolean) {
    await RollcallCommand.resetCalled(scope);
    // 重置只改计数，名册条目不变；重载同时拿到准确的 total / remaining
    await rosterStore.load(scope);
    if (notify) messageStore.show("已重置已点名单");
  }

  /** 没有记录可展示的结束：不弹“保存失败”，只说明原因 */
  #stopWithoutRecord(message: string) {
    this.#pendingStop = false;
    this.#savedRecord = null;
    this.currentName = null;
    this.phase = RollcallPhase.Idle;
    messageStore.show(message);
  }

  #undoShow() {
    this.#pendingStop = false;
    // 必须回 null：页面把"非空 currentName"当作正在展示的名字（大字、主色），
    // 填占位文案会被当成刚点到的人。
    this.currentName = null;
    this.phase = RollcallPhase.Idle;
  }
}

export const rollcallEngine = new RollcallEngine();
