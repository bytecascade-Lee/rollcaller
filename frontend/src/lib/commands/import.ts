import {invoke} from "@tauri-apps/api/core";
import type {ImportChoices, ImportPlan, ImportResult, SheetPreview} from "$types";

/** 预览文件：一次读回全部工作表（每张表自带前若干行与行列数） */
export async function preview(filePath: string) {
  return await invoke<SheetPreview[]>("preview_excel", {
    filePath: filePath,
  });
}

/**
 * 只读生成导入清单
 */
export async function plan(
  filePath: string,
  sheetName: string,
  headerRows: number,
  studentNoColumn: number,
  nameColumn: number,
  classColumn: number | null,
  choices: ImportChoices,
) {
  return await invoke<ImportPlan>("plan_import", {
    filePath: filePath,
    sheetName: sheetName,
    headerRows: headerRows,
    studentNoColumn: studentNoColumn,
    nameColumn: nameColumn,
    classColumn: classColumn,
    choices: choices,
  });
}

/** 执行导入：清单里仍有阻断项时返回 Blocked */
export async function load(
  filePath: string,
  sheetName: string,
  headerRows: number,
  studentNoColumn: number,
  nameColumn: number,
  classColumn: number | null,
  choices: ImportChoices,
) {
  return await invoke<ImportResult>("import_excel", {
    filePath: filePath,
    sheetName: sheetName,
    headerRows: headerRows,
    studentNoColumn: studentNoColumn,
    nameColumn: nameColumn,
    classColumn: classColumn,
    choices: choices,
  });
}
