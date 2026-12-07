import {invoke} from "@tauri-apps/api/core";
import {RollcallRecord} from "$types/RollcallRecord";
import {Record} from "$types/Record";

export async function list() {
  return await invoke<RollcallRecord[]>("record_list");
}

export async function list_by_student_nos(student_nos: string[]) {
  return await invoke<RollcallRecord[]>("record_get_by_student_nos", {
    // Tauri v2 按 camelCase 收参数，Rust 侧的 `student_nos` 必须写成 `studentNos`
    studentNos: student_nos,
  });
}

export async function create(record: Record) {
  return await invoke<RollcallRecord>("record_single_create", {
    record: record,
  });
}

export async function update(ids: bigint[], attendance_status: number, remark: string) {
  return await invoke<RollcallRecord[]>("record_batch_update", {
    ids: ids,
    attendanceStatus: attendance_status,
    remark: remark,
  });
}

export async function update_attendance_status(ids: bigint[], attendance_status: number) {
  return await invoke<RollcallRecord[]>("record_batch_update_attendance_status", {
    ids: ids,
    attendanceStatus: attendance_status,
  });
}

export async function update_remark(ids: bigint[], remark: string) {
  return await invoke<RollcallRecord[]>("record_batch_update_remark", {
    ids: ids,
    remark: remark,
  });
}

export async function expose(path: string, ids: bigint[]) {
  return await invoke("record_export", {
    path: path,
    ids: ids,
  });
}
