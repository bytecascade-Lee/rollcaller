import {invoke} from "@tauri-apps/api/core";
import {AttendanceStatus} from "$types";

export async function list() {
  let statuses = await invoke<AttendanceStatus[]>("attendance_status_list", {});
  return new Map(statuses.map((status) => [status.id, status]));
}

/**
 * 修改出勤状态的名称 / 底色 / 字色 / 备注
 * [TODO]: 新建（`attendance_status_create`）暂不封装：后端当前的入参是整行，
 *   `id` 由调用方给，而新状态的 id 应该由数据库分配。
 */
export async function update(status: AttendanceStatus) {
  void (await invoke("attendance_status_update", {attendanceStatus: status}));
}
