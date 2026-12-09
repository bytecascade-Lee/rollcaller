import {invoke} from "@tauri-apps/api/core";

export async function app_form() {
  return await invoke<string>("app_form");
}
