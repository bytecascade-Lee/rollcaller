import {RollcallRecord} from "$types/RollcallRecord";
import type {RecordGroupMetaData} from "$types/RecordGroupMetaData";
import {attendanceStatusStore, recordStore} from "$stores";
import {messageStore} from "$stores/messageStore.svelte";
import {RecordCommand} from "$commands";

class RecordService {
  #groupColors = ["#e94f4f", "#eea700", "#45c06e", "#00adcf", "#c442de"];
  /** 刚被就地改过状态的那条记录：单元格据此亮一圈，600ms 后自动清掉 */
  #lastChangedId = $state<bigint | null>(null);
  #flashTimer: ReturnType<typeof setTimeout> | null = null;

  get groupColors(): string[] {
    return this.#groupColors;
  }

  get lastChangedId(): bigint | null {
    return this.#lastChangedId;
  }

  group(records: RollcallRecord[]) {
    let result: RecordGroupMetaData[] = [];
    if (records.length == 0) return result;

    let lastSessionId = "";
    let groupIndex = -1;
    for (let i = 0; i < records.length; i++) {
      let currentSessionId = records[i].session_id;
      if (currentSessionId != lastSessionId) {
        lastSessionId = currentSessionId;
        let rowspan = 0;
        groupIndex++;
        while (i + rowspan < records.length && currentSessionId == records[i + rowspan].session_id) {
          rowspan++;
        }
        result.push({
          groupIndex: groupIndex,
          isStart: true,
          rowspan: rowspan,
        });
      } else {
        result.push({
          groupIndex: groupIndex,
          isStart: false,
          rowspan: 0,
        });
      }
    }
    return result;
  }

  // 未做防抖：实测端到端写入+查询耗时约 8-12ms，体感即时；
  // 用户两次点击同一记录的最小间隔 >400ms，不存在快速连击场景；
  // 即使误触连击，最坏结果仅多一次 UPDATE，SQLite 可轻松承受。
  // 防抖需维护乐观更新+超时回滚的状态机，复杂度收益比不划算。
  async updateToNextStatus(id: bigint, attendanceStatusId: number) {
    let status = attendanceStatusStore.nextStatus(attendanceStatusId);
    try {
      let result = await RecordCommand.update_attendance_status([id], status ? Number(status.id) : 1);
      recordStore.upsert(result[0]);
      this.#flash(result[0].id);
    } catch (e) {
      messageStore.show(e);
    }
  }

  /** 变更高亮：只记最后一条，连点不同格子时后一条接管（旧定时器作废） */
  #flash(id: bigint) {
    this.#lastChangedId = id;
    if (this.#flashTimer !== null) clearTimeout(this.#flashTimer);
    this.#flashTimer = setTimeout(() => {
      this.#lastChangedId = null;
      this.#flashTimer = null;
    }, 600);
  }
}

export const recordService = new RecordService();
