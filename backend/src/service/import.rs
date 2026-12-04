use crate::common::entity::import::SheetPreview;
use crate::common::entity::student::Student;
use crate::common::enums::student::StudentBatchCreateResult;
use crate::service::student;
use anyhow::anyhow;
use calamine::{Data, Range, Reader, Sheets};
use rbatis::RBatis;
use std::collections::HashMap;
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

/// 读表：全流程唯一的取表入口，避免 preview 与 import 各自解析导致表错配
fn read_sheet(workbook: &mut Workbook, name: &str) -> anyhow::Result<Range<Data>> {
    workbook
        .worksheet_range(name)
        .map_err(|e| anyhow!("无法读取工作表「{name}」：{e}"))
}

/// 预览：逐表读取前 `PREVIEW_ROWS` 行原始数据，不解析表头/列映射
///
/// 返回顺序即工作簿内顺序；调用方按名字回传要导入的工作表，故不额外校验名字唯一性（Excel 已保证）。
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

/// 导入：解析指定工作表 → 批量创建学生
///
/// `decisions` 用于处理「已删除但姓名不同」的冲突，键为学号，值为 `true`（覆写）/ `false`（保留）。
/// 首次导入传空 map，若返回 `DecisionRequired`，前端展示冲突后由用户决策，二次调用时传入。
pub async fn import(
    rb: &RBatis,
    path: &Path,
    sheet_name: &str,
    header_rows: usize,
    student_no_column: usize,
    name_column: usize,
    decisions: HashMap<String, bool>,
) -> anyhow::Result<StudentBatchCreateResult> {
    let mut workbook = open(path)?;
    let sheet = read_sheet(&mut workbook, sheet_name)?;

    let mut students = Vec::new();

    for (row_idx, row) in sheet.rows().enumerate() {
        if row_idx < header_rows {
            continue;
        }

        let student_no = row.get(student_no_column).map(|c| c.to_string()).unwrap_or_default();
        let name = row.get(name_column).map(|c| c.to_string()).unwrap_or_default();

        if student_no.is_empty() && name.is_empty() {
            continue;
        }

        students.push(Student::new(&student_no, &name));
    }

    info!(sheet = %sheet_name, parsed = students.len(), "解析工作表");
    student::batch_create(rb, students, decisions).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::pool::fixture;
    use crate::service::export;
    use rust_xlsxwriter::Workbook;
    use std::path::PathBuf;

    fn run<T>(future: impl std::future::Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    /// 源数据目录：CSV 是唯一受版本管理的形态
    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("backend 应有父目录")
            .join("resources/tests/fixtures")
    }

    /// 只支持无引号、无逗号单元格——fixture 由我们自己维护，够用
    fn read_csv(path: &Path) -> Vec<Vec<String>> {
        std::fs::read_to_string(path)
            .unwrap_or_else(|err| panic!("读取 {} 失败: {err}", path.display()))
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split(',').map(|cell| cell.trim().to_string()).collect())
            .collect()
    }

    /// CSV 转 xlsx，生成到 `data/tests/test-{uuid[..8]}` 下
    ///
    /// 不直接读 CSV 而绕一趟 xlsx：导入真正会踩的是表头行数与列索引，
    /// 这两样只有走 calamine 才能验证。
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
        match run(import(&fx, &xlsx, "学生", 1, 1, 2, HashMap::new())).expect("导入应成功") {
            StudentBatchCreateResult::Insert(rows) => assert_eq!(rows.len(), expected.len()),
            other => panic!("期望 Insert，实际 {other:?}"),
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

    /// 回归：只有表头的表曾让 `batch_create` 因 usize 下溢 panic
    #[test]
    fn header_only_sheet_imports_nothing() {
        let fx = fixture::setup();
        let xlsx = csv_to_xlsx("students-header-only.csv", "学生");

        match run(import(&fx, &xlsx, "学生", 1, 1, 2, HashMap::new())).expect("空表不应报错") {
            StudentBatchCreateResult::Upsert(rows) => assert!(rows.is_empty()),
            other => panic!("期望空 Upsert，实际 {other:?}"),
        }

        assert!(run(student::get_all(&*fx)).expect("查询学生").is_empty());
    }
}
