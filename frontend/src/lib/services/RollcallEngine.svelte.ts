import type {Record, RollcallRecord} from "$types";
import {RollcallEvent, RollcallPhase} from "$types";
import {RecordCommand, RollcallCommand} from "$commands";
import {rosterStore} from "$stores/rosterStore.svelte";
import {recordStore} from "$stores/recordStore.svelte";
import {messageStore} from "$stores/messageStore.svelte";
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
 * 转换规则：
 * - Idle      + Start       → Animating    重置会话，启动滚动动画
 * - Animating + AnimateDone → Picking      停止动画，随机选人
 * - Animating + UserStop    → Picking      强制，设置 pendingStop
 * - Picking   + UserStop    →              忽略（选人+存库事务必须走完）
 * - Picking   + PickDone    → Showing      展示名字，写入数据库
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
  called = $state<bigint[]>([]);

  /** 用户暂停标记：不打断当前事务，仅在自然中断点（ShowDone）生效 */
  #pendingStop = $state(false);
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
  toggle() {
    if (this.phase === RollcallPhase.Idle) {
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
      );
      this.#dispatch(RollcallEvent.Start);
    } else {
      this.#dispatch(RollcallEvent.UserStop);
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
      const roster = rosterStore.roster;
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

  /** Picking：随机选人 → 展示名字 → 写入数据库，事务必须完整走完 */
  async #runPicking() {
    try {
      // 只读一次：范围过滤会造新数组，循环里反复读会看到不同的快照
      const roster = rosterStore.roster;
      if (this.called.length == roster.length) {
        // 全部点过一遍：这是「重复点到同一人」最直接的解释线索
        console.debug("[rollcall] 候选已抽空，重置已点列表", `已点=${this.called.length}`);
        this.called = [];
      }
      let ids = roster.map((s) => s.id);
      if (!this.allowRepetition) {
        ids = ids.filter((id) => !this.called.includes(id));
      }
      //* 引入第二次检查，暂时确保一直有人被点到
      if (ids.length === 0) {
        console.debug("[rollcall] 过滤后无候选，兜底重置已点列表", `学生=${roster.length}`);
        this.called = [];
        ids = roster.map((s) => s.id);
      }
      if (ids.length === 0) throw new Error("当前范围下没有可点的学生");
      const studentId = await RollcallCommand.pick(ids);
      this.called = [...this.called, studentId];
      const student = roster.find((s) => s.id === studentId);
      // 找不到就停在这一步：记录里的班级是"点名那一刻该生所在班级"，拿不到班级
      // 就只能写默认班，而这条错记录事后无从发现。宁可这一轮失败并提示
      if (!student) throw new Error(`点名返回的学生 ${studentId} 不在当前名单里`);

      // PickDone → Showing：展示学生名字 + 显式写入数据库
      this.phase = RollcallPhase.Showing;
      this.currentName = student.name;
      const record: Record = {
        id: null,
        student_id: studentId,
        // [TODO]: 记录点名那一刻该生所在班级；日后这条由后端自己填，前端不再参与
        class_id: student.class_id,
        attendance_status: 2n, // 出勤
        remark: null,
        rollcall_at: new Date().toISOString(),
        session_id: this.#sessionId,
      };
      this.#savedRecord = await RecordCommand.create(record);
      this.#dispatch(RollcallEvent.SaveSuccess);
      console.debug("[rollcall] 本轮完成", `${this.completedTimes}/${this.totalTimes}`, student.name);
      ttsController.speak(student.name);
    } catch (e) {
      // SaveFailed：撤销展示的名字，重置状态
      this.#savedRecord = null;
      this.#dispatch(RollcallEvent.SaveFailed);
      messageStore.show("点名保存失败：" + e);
    }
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
