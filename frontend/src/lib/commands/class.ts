import {invoke} from "@tauri-apps/api/core";
import type {ClassTable} from "$types/ClassTable";

export async function list() {
  return await invoke<ClassTable[]>("class_list");
}

export async function create(name: string, color: string) {
  return await invoke<ClassTable>("class_create", {name: name, color: color});
}

export async function update(id: number, name: string, color: string) {
  return await invoke<ClassTable>("class_update", {id: id, name: name, color: color});
}

export async function archive(id: number) {
  void (await invoke("class_archive", {id: id}));
}

export async function restore(id: number) {
  void (await invoke("class_restore", {id: id}));
}

export async function remove(id: number) {
  void (await invoke("class_delete", {id: id}));
}
