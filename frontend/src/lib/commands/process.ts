import {invoke} from "@tauri-apps/api/core";

/**
 * 退出应用
 */
export async function exit() {
  await invoke("process_exit");
}
