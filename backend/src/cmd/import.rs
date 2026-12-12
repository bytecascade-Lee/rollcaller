use crate::cmd::{IpcTimer, ipc_err};
use crate::common::entity::import::SheetPreview;
use crate::common::enums::import::{ImportChoices, ImportPlan, ImportResult};
use crate::database::pool;
use crate::service::import;
use std::path::Path;

/// 预览 Excel 文件：读取每张工作表的前若干行（行数见 `import_service::PREVIEW_ROWS`）
#[tauri::command]
pub async fn preview_excel(file_path: String) -> Result<Vec<SheetPreview>, String> {
    let _timer = IpcTimer::new("preview_excel");
    let path = Path::new(&file_path);
    import::preview(path).map_err(|e| ipc_err("preview_excel", e))
}

/// 只读生成导入计划
#[tauri::command]
pub async fn plan_import(
    file_path: String,
    sheet_name: String,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
    class_column: Option<usize>,
    choices: ImportChoices,
) -> Result<ImportPlan, String> {
    let _timer = IpcTimer::new("plan_import");
    let rb = pool::database().await.map_err(|e| ipc_err("plan_import", e))?;
    let path = Path::new(&file_path);
    import::plan(
        &rb,
        path,
        &sheet_name,
        header_rows,
        student_no_column,
        name_column,
        class_column,
        &choices,
    )
    .await
    .map_err(|e| ipc_err("plan_import", e))
}

/// 导入 Excel 文件
///
/// `sheet_name` 指定要导入的工作表（按名字，原样回传预览时给出的值）；
/// `student_no_column` / `name_column` 为学号列、姓名列的序号（0 起）。
/// 计划里仍有阻断项时返回 [`ImportResult::Blocked`]，一条都不写。
#[tauri::command]
pub async fn import_excel(
    file_path: String,
    sheet_name: String,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
    class_column: Option<usize>,
    choices: ImportChoices,
) -> Result<ImportResult, String> {
    let _timer = IpcTimer::new("import_excel");
    let rb = pool::database().await.map_err(|e| ipc_err("import_excel", e))?;
    let path = Path::new(&file_path);
    import::import(
        &rb,
        path,
        &sheet_name,
        header_rows,
        student_no_column,
        name_column,
        class_column,
        &choices,
    )
    .await
    .map_err(|e| ipc_err("import_excel", e))
}
