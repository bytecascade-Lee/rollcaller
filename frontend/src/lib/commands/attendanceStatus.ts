import {invoke} from "@tauri-apps/api/core";
import {AttendanceStatus} from "$types";

export async function list() {
  let statuses = await invoke<AttendanceStatus[]>("attendance_status_list", {});
  return new Map(statuses.map((status) => [Number(status.id), status]));
}

/** 新建状态，id 由数据库分配 */
export async function create(name: string, color: string) {
  return await invoke<AttendanceStatus>("attendance_status_create", {name, color});
}

/** 改名 + 改色 */
export async function update(id: number, name: string, color: string) {
  return await invoke<AttendanceStatus>("attendance_status_update", {id, name, color});
}

/** 软删除；历史记录仍能显示这个名字 */
export async function remove(id: number) {
  void (await invoke("attendance_status_delete", {id}));
}

export async function restore(id: number) {
  void (await invoke("attendance_status_restore", {id}));
}
