pub mod apply;
pub mod classify;

use crate::common::entity::import::SheetPreview;
use crate::common::enums::import::{ImportChoices, ImportPlan, ImportResult};
use crate::service::import::apply::apply_plan;
use crate::service::import::classify::{SourceRow, build_plan};
use crate::service::student;
use anyhow::anyhow;
use calamine::{Data, Range, Reader, Sheets};
use rbatis::RBatis;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use tracing::info;

/// 单张工作表预览的行数上限
pub const PREVIEW_ROWS: usize = 5;

/// 按扩展名/魔数分派到 Xls / Xlsx / Xlsb / Ods（`open_workbook_auto` 先看扩展名，认不出再逐个嗅探）
type Workbook = Sheets<BufReader<File>>;

fn open(path: &Path) -> anyhow::Result<Workbook> {
    Ok(calamine::open_workbook_auto(path)?)
}

/// 读表
fn read_sheet(workbook: &mut Workbook, name: &str) -> anyhow::Result<Range<Data>> {
    workbook
        .worksheet_range(name)
        .map_err(|e| anyhow!("无法读取工作表「{name}」：{e}"))
}

/// 预览：逐表读取前 `PREVIEW_ROWS` 行原始数据，不解析表头/列映射
pub fn preview(path: &Path) -> anyhow::Result<Vec<SheetPreview>> {
    let mut workbook = open(path)?;
    let names = workbook.sheet_names();
    if names.is_empty() {
        return Err(anyhow!("工作簿内没有任何工作表"));
    }

    let mut sheets = Vec::with_capacity(names.len());
    for name in names {
        let sheet = read_sheet(&mut workbook, &name)?;
        let rows = sheet
            .rows()
            .take(PREVIEW_ROWS)
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect();
        sheets.push(SheetPreview {
            name,
            rows,
            total_rows: sheet.height(),
            total_columns: sheet.width(),
        });
    }

    info!(path = %path.display(), sheets = sheets.len(), "预览工作簿");
    Ok(sheets)
}

/// 解析工作表：按列映射取学号与姓名，两端空白一律去掉
fn read_rows(
    workbook: &mut Workbook,
    sheet_name: &str,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
) -> anyhow::Result<Vec<SourceRow>> {
    let sheet = read_sheet(workbook, sheet_name)?;
    let mut rows = Vec::new();

    for (index, row) in sheet.rows().enumerate() {
        if index < header_rows {
            continue;
        }
        let student_no = cell_text(row, student_no_column);
        let name = cell_text(row, name_column);
        if student_no.is_empty() && name.is_empty() {
            continue;
        }
        rows.push(SourceRow::new(index + 1, &student_no, &name));
    }

    Ok(rows)
}

/// 去除首尾空白后的单元格文本
fn cell_text(row: &[Data], index: usize) -> String {
    row.get(index)
        .map(|value| value.to_string().trim().to_string())
        .unwrap_or_default()
}

/// 只读生成导入计划
pub async fn plan(
    rb: &RBatis,
    path: &Path,
    sheet_name: &str,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
    choices: &ImportChoices,
) -> anyhow::Result<ImportPlan> {
    let mut workbook = open(path)?;
    let rows = read_rows(&mut workbook, sheet_name, header_rows, student_no_column, name_column)?;

    // 同一学号在文件里出现多次只查一次；`IN ()` 是非法 SQL，空列表直接跳过查询
    let mut student_nos: Vec<String> = rows.iter().map(|row| row.student_no.clone()).collect();
    student_nos.sort();
    student_nos.dedup();
    student_nos.retain(|student_no| !student_no.is_empty());

    let existing = if student_nos.is_empty() {
        Vec::new()
    } else {
        student::get_by_student_nos(rb, student_nos).await?
    };

    let plan = build_plan(&rows, &existing, choices);
    info!(
        sheet = %sheet_name,
        rows = plan.rows.len(),
        conflicts = plan.name_conflicts.len(),
        blocked = plan.has_blockers(),
        "生成导入计划"
    );
    Ok(plan)
}

/// 执行导入
///
/// 重新生成一次计划再写入数据库，因为前端持有的只是视图，文件或库在预览之后被改动过时，
/// 以这一次判定为准。存在阻断项时需要用户继续裁决。
pub async fn import(
    rb: &RBatis,
    path: &Path,
    sheet_name: &str,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
    choices: &ImportChoices,
) -> anyhow::Result<ImportResult> {
    let plan = plan(rb, path, sheet_name, header_rows, student_no_column, name_column, choices).await?;

    if plan.has_blockers() {
        info!(sheet = %sheet_name, rows = plan.rows.len(), "导入计划仍有阻断项，未写入");
        return Ok(ImportResult::Blocked(plan));
    }

    Ok(ImportResult::Imported(apply_plan(rb, &plan).await?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::enums::import::RowAction;
    use crate::database::pool::fixture;
    use crate::service::export;
    use rust_xlsxwriter::Workbook;
    use std::path::PathBuf;

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    /// 源数据目录：CSV 是唯一受版本管理的形态
    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("backend 应有父目录")
            .join("resources/tests/fixtures")
    }

    /// 只支持无引号、无逗号单元格
    fn read_csv(path: &Path) -> Vec<Vec<String>> {
        std::fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("读取 {} 失败: {err}", path.display()))
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split(',').map(|cell| cell.trim().to_string()).collect())
            .collect()
    }

    /// CSV 转 xlsx，生成到 `data/tests/test-{uuid[..8]}` 下
    fn csv_to_xlsx(name: &str, sheet: &str) -> PathBuf {
        let rows = read_csv(&fixtures_dir().join(name));
        let dir = crate::config::app_paths::data_dir();
        std::fs::create_dir_all(dir).expect("创建测试数据目录");
        let xlsx = dir.join(format!("{}.xlsx", &uuid::Uuid::new_v4().to_string()[..8]));

        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet().set_name(sheet).expect("设置工作表名");
        for (row_index, row) in rows.iter().enumerate() {
            for (col_index, cell) in row.iter().enumerate() {
                worksheet
                    .write_string(row_index as u32, col_index as u16, cell.as_str())
                    .expect("写入单元格");
            }
        }
        workbook.save(&xlsx).expect("保存 xlsx");
        xlsx
    }

    fn read_xlsx(path: &Path) -> Vec<Vec<String>> {
        let mut workbook: Sheets<BufReader<File>> = calamine::open_workbook_auto(path).expect("打开 xlsx");
        workbook
            .worksheet_range_at(0)
            .expect("应有工作表")
            .expect("读取工作表失败")
            .rows()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect()
    }

    /// 跨层流程：CSV -> xlsx -> 导入 -> 落库 -> 导出 -> 读回
    #[test]
    fn csv_fixture_imports_then_exports() {
        let fx = fixture::setup();
        let source = read_csv(&fixtures_dir().join("students.csv"));
        let mut expected: Vec<(String, String)> = source[1..].iter().map(|row| (row[1].clone(), row[2].clone())).collect();

        let xlsx = csv_to_xlsx("students.csv", "学生");
        match run(import(&fx, &xlsx, "学生", 1, 1, 2, &ImportChoices::default())).expect("导入应成功") {
            ImportResult::Imported(outcome) => assert_eq!(outcome.inserted.len(), expected.len()),
            other => panic!("期望 Imported，实际 {other:?}"),
        }

        let students = run(student::get_all(&*fx)).expect("查询学生");
        assert_eq!(students.len(), expected.len());
        let ids: Vec<i64> = students.iter().map(|row| row.id).collect();

        let exported = xlsx.with_file_name(format!("{}.xlsx", &uuid::Uuid::new_v4().to_string()[..8]));
        run(export::export_students(&fx, &exported, ids)).expect("导出应成功");

        let rows = read_xlsx(&exported);
        assert_eq!(rows[0], vec!["序号", "学号", "姓名"]);
        let mut got: Vec<(String, String)> = rows[1..].iter().map(|row| (row[1].clone(), row[2].clone())).collect();
        got.sort();
        expected.sort();
        assert_eq!(got, expected);
    }

    /// 回归：只有表头的表曾让批量创建因 usize 下溢 panic
    #[test]
    fn header_only_sheet_imports_nothing() {
        let fx = fixture::setup();
        let xlsx = csv_to_xlsx("students-header-only.csv", "学生");

        match run(import(&fx, &xlsx, "学生", 1, 1, 2, &ImportChoices::default())).expect("空表不应报错") {
            ImportResult::Imported(outcome) => assert!(outcome.inserted.is_empty()),
            other => panic!("期望空 Imported，实际 {other:?}"),
        }

        assert!(run(student::get_all(&*fx)).expect("查询学生").is_empty());
    }

    /// 重新导入一份没变的名单：全部自动跳过，库里一条不多
    #[test]
    fn reimporting_same_roster_skips_everything() {
        let fx = fixture::setup();
        let xlsx = csv_to_xlsx("students.csv", "学生");

        run(import(&fx, &xlsx, "学生", 1, 1, 2, &ImportChoices::default())).expect("首次导入应成功");
        let before = run(student::get_all(&*fx)).expect("查询学生").len();

        let plan = run(plan(&fx, &xlsx, "学生", 1, 1, 2, &ImportChoices::default())).expect("预检应成功");
        assert!(!plan.has_blockers(), "重导同一份名单不该有阻断项");
        assert!(
            plan.rows.iter().all(|row| row.action == RowAction::Skip),
            "每一行都应判为跳过，实际 {:?}",
            plan.rows.iter().map(|row| row.action).collect::<Vec<_>>()
        );

        match run(import(&fx, &xlsx, "学生", 1, 1, 2, &ImportChoices::default())).expect("重导应成功") {
            ImportResult::Imported(outcome) => assert!(outcome.inserted.is_empty()),
            other => panic!("期望 Imported，实际 {other:?}"),
        }
        assert_eq!(run(student::get_all(&*fx)).expect("查询学生").len(), before);
    }
}
