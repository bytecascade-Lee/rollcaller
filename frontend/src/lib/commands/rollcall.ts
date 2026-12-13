import {invoke} from "@tauri-apps/api/core";
import type {DrawOutcome, DrawRequest, RollcallRoster, RollcallScope} from "$types";

export async function roster(scope: RollcallScope) {
  return await invoke<RollcallRoster>("rollcall_roster", {
    scope: scope,
  });
}

export async function draw(req: DrawRequest) {
  return await invoke<DrawOutcome>("rollcall_draw", {
    req: req,
  });
}

export async function resetCalled(scope: RollcallScope) {
  void (await invoke("rollcall_reset_called", {
    scope: scope,
  }));
}
