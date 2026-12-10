import {invoke} from "@tauri-apps/api/core";
import type {StudentsTagsTable} from "$types/StudentsTagsTable";
import type {TagTable} from "$types/TagTable";

export async function list() {
  return await invoke<TagTable[]>("tag_list");
}

export async function create(name: string, color: string) {
  return await invoke<TagTable>("tag_create", {name, color});
}

export async function update(id: number, name: string, color: string) {
  return await invoke<TagTable>("tag_update", {id, name, color});
}

export async function remove(id: number) {
  void (await invoke("tag_delete", {id}));
}

/** 全部活跃学生的标签边 */
export async function listEdges() {
  return await invoke<StudentsTagsTable[]>("student_tag_list");
}

/** 批量打 / 去标签，返回受影响学生的边 */
export async function applyEdges(ids: number[], add: number[], remove: number[]) {
  return await invoke<StudentsTagsTable[]>("student_tag_apply", {ids, add, remove});
}
