use crate::common::entity::attendance_status::AttendanceStatus;
use crate::common::entity::class::{ClassTable, DEFAULT_CLASS_DISPLAY_NAME, DEFAULT_CLASS_ID};
use crate::common::entity::student::StudentTable;
use crate::common::entity::tag::{StudentsTagsTable, TagTable};
use crate::repo::{attendance_status, class, record, tag};
use anyhow::{Context, anyhow};
use jiff::tz::TimeZone;
use rbatis::RBatis;
use rbs::value;
use rust_xlsxwriter::{ExcelDateTime, Format, FormatAlign, Workbook};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Instant;
use tracing::info;

mod width;

use width::ColumnWidths;

/// 表头字号（磅）
const HEADER_FONT_SIZE: f64 = 14.0;
/// 正文字号（磅）
const CONTENT_FONT_SIZE: f64 = 12.0;
/// 普通列的宽度上限（像素）
const COLUMN_CAP: u32 = 420;
/// 备注列宽度上限（像素），超出部分靠 `set_text_wrap` 换行，不再继续撑宽
const REMARK_CAP: u32 = 300;
/// 点名时间的单元格格式，Excel 原生日期格式，`年月日` 是字面量，不受打开者 locale 影响
const TIME_NUM_FORMAT: &str = r#"yyyy"年"mm"月"dd"日" hh:mm:ss"#;
/// 时间列的宽度样本，与 `TIME_NUM_FORMAT` 的显示等宽
const TIME_WIDTH_SAMPLE: &str = "0000年00月00日 00:00:00";
/// 学生导出的表头
const STUDENT_HEADERS: [&str; 5] = ["序号", "学号", "姓名", "班级", "标签"];
/// 历史记录导出的表头
const RECORD_HEADERS: [&str; 7] = ["序号", "学号", "姓名", "班级", "状态", "备注", "点名时间"];
/// 一个学生有多个标签时的分隔符；导入暂不支持标签列
const TAG_SEPARATOR: &str = ", ";
/// 归档班级在导出里的后缀，历史记录仍要能区分当时已退役的班级
const ARCHIVED_CLASS_SUFFIX: &str = "(归档)";

/// 表头格式
fn header_format() -> Format {
    Format::new()
        .set_align(FormatAlign::Center)
        .set_font_name("微软雅黑")
        .set_font_size(HEADER_FONT_SIZE)
        .set_bold()
}

/// 正文格式
fn content_format() -> Format {
    Format::new()
        .set_align(FormatAlign::Center)
        .set_font_name("微软雅黑")
        .set_font_size(CONTENT_FONT_SIZE)
}

/// 班级 id -> 展示名；默认班级用展示名，归档班带后缀
fn class_name_map(classes: &[ClassTable]) -> HashMap<i64, String> {
    classes
        .iter()
        .map(|row| {
            let name = if row.is_archived {
                format!("{}{}", row.name, ARCHIVED_CLASS_SUFFIX)
            } else {
                row.name.clone()
            };
            (row.id, name)
        })
        .collect()
}

fn display_class_name(class_id: i64, names: &HashMap<i64, String>) -> &str {
    if class_id == DEFAULT_CLASS_ID {
        DEFAULT_CLASS_DISPLAY_NAME
    } else {
        names.get(&class_id).map(String::as_str).unwrap_or("")
    }
}

/// 状态 id -> 名称；含已软删除的状态，历史记录仍要导出当时的名字
fn status_name_map(statuses: &[AttendanceStatus]) -> HashMap<i64, &str> {
    statuses.iter().map(|row| (row.id, row.name.as_str())).collect()
}

fn display_status_name<'a>(status_id: i64, names: &'a HashMap<i64, &'a str>) -> &'a str {
    names.get(&status_id).copied().unwrap_or("未知状态")
}

/// 学生 -> 逗号分隔的标签文本；按标签 id 排序，导出结果稳定
fn tags_by_student(students: &[StudentTable], tags: &[TagTable], edges: &[StudentsTagsTable]) -> HashMap<i64, String> {
    let mut assigned: HashMap<i64, HashSet<i64>> = HashMap::new();
    for edge in edges {
        assigned.entry(edge.student_id).or_default().insert(edge.tag_id);
    }

    students
        .iter()
        .map(|student| {
            let names = tags
                .iter()
                .filter(|tag| assigned.get(&student.id).is_some_and(|set| set.contains(&tag.id)))
                .map(|tag| tag.name.as_str())
                .collect::<Vec<_>>()
                .join(TAG_SEPARATOR);
            (student.id, names)
        })
        .collect()
}

pub async fn export_students(rb: &RBatis, path: &Path, ids: Vec<i64>) -> anyhow::Result<()> {
    if ids.is_empty() {
        return Err(anyhow!("长度为0，没有待导出的学生。"));
    }
    let started = Instant::now();
    let students = StudentTable::select_by_map(rb, value! {"id": ids.clone()}).await?;
    let classes = class::select_all(rb).await?;
    let class_names = class_name_map(&classes);
    let tags = tag::select_all(rb).await?;
    let edges = tag::select_student_tags_by_students(rb, ids).await?;
    let tags_by_student = tags_by_student(&students, &tags, &edges);

    let mut workbook = Workbook::new();
    let header_format = header_format();
    let content_format = content_format();
    let worksheet = workbook.add_worksheet();

    // 宽度与写单元格解耦：先按内容算好每列，再统一写回
    let mut widths = ColumnWidths::new(&[COLUMN_CAP; 5]);
    for (column, title) in STUDENT_HEADERS.into_iter().enumerate() {
        widths.observe(column, title, HEADER_FONT_SIZE);
    }
    widths.observe(0, &students.len().to_string(), CONTENT_FONT_SIZE);
    for student in &students {
        widths.observe(1, &student.student_no, CONTENT_FONT_SIZE);
        widths.observe(2, &student.name, CONTENT_FONT_SIZE);
        widths.observe(3, display_class_name(student.class_id, &class_names), CONTENT_FONT_SIZE);
        widths.observe(
            4,
            tags_by_student.get(&student.id).map(String::as_str).unwrap_or_default(),
            CONTENT_FONT_SIZE,
        );
    }

    for (column, title) in STUDENT_HEADERS.into_iter().enumerate() {
        worksheet.write_with_format(0, column as u16, title, &header_format)?;
    }
    for (index, student) in students.iter().enumerate() {
        let row = index as u32 + 1;
        worksheet.write_with_format(row, 0, row, &content_format)?;
        worksheet.write_with_format(row, 1, &student.student_no, &content_format)?;
        worksheet.write_with_format(row, 2, &student.name, &content_format)?;
        worksheet.write_with_format(row, 3, display_class_name(student.class_id, &class_names), &content_format)?;
        worksheet.write_with_format(
            row,
            4,
            tags_by_student.get(&student.id).map(String::as_str).unwrap_or_default(),
            &content_format,
        )?;
    }

    widths.apply(worksheet)?;
    workbook.save(path).context("保存失败")?;
    info!(
        kind = "students",
        rows = students.len(),
        path = %path.display(),
        size_B = %path.metadata().map_or_else(|_| "获取失败".to_string(), |m| m.len().to_string()) ,
        elapsed_ms = started.elapsed().as_millis(),
        "学生数据导出完成"
    );

    Ok(())
}

pub async fn export_records(rb: &RBatis, path: &Path, ids: Vec<i64>) -> anyhow::Result<()> {
    if ids.is_empty() {
        return Err(anyhow!("长度为0，没有待导出的历史记录。"));
    }
    let started = Instant::now();

    // 纯读取：直接使用连接池执行，不开启事务
    let records = record::select_by_ids(rb, ids).await?;
    let classes = class::select_all(rb).await?;
    let class_names = class_name_map(&classes);
    let statuses = attendance_status::select_all(rb).await?;
    let status_names = status_name_map(&statuses);

    let mut workbook = Workbook::new();
    let header_format = header_format();
    let content_format = content_format();
    let remark_format = content_format.clone().set_text_wrap();
    let time_format = content_format.clone().set_num_format(TIME_NUM_FORMAT);
    let worksheet = workbook.add_worksheet();

    let mut widths = ColumnWidths::new(&[
        COLUMN_CAP, COLUMN_CAP, COLUMN_CAP, COLUMN_CAP, COLUMN_CAP, REMARK_CAP, COLUMN_CAP,
    ]);
    for (column, title) in RECORD_HEADERS.into_iter().enumerate() {
        widths.observe(column, title, HEADER_FONT_SIZE);
    }
    widths.observe(0, &records.len().to_string(), CONTENT_FONT_SIZE);
    // 时间是 Excel 序列号，宽度由格式串决定而不是由数据值决定，所以喂固定样本
    widths.observe(6, TIME_WIDTH_SAMPLE, CONTENT_FONT_SIZE);
    for record in &records {
        widths.observe(1, &record.student_no, CONTENT_FONT_SIZE);
        widths.observe(2, &record.name, CONTENT_FONT_SIZE);
        widths.observe(3, display_class_name(record.class_id, &class_names), CONTENT_FONT_SIZE);
        widths.observe(
            4,
            display_status_name(record.attendance_status, &status_names),
            CONTENT_FONT_SIZE,
        );
        widths.observe(5, record.remark.as_deref().unwrap_or_default(), CONTENT_FONT_SIZE);
    }

    for (column, title) in RECORD_HEADERS.into_iter().enumerate() {
        worksheet.write_with_format(0, column as u16, title, &header_format)?;
    }

    // 时区在循环外取一次，避免逐行重复读系统时区
    let time_zone = TimeZone::system();
    for (index, record) in records.iter().enumerate() {
        let row = index as u32 + 1;
        worksheet.write_with_format(row, 0, row, &content_format)?;
        worksheet.write_with_format(row, 1, &record.student_no, &content_format)?;
        worksheet.write_with_format(row, 2, &record.name, &content_format)?;
        worksheet.write_with_format(row, 3, display_class_name(record.class_id, &class_names), &content_format)?;
        worksheet.write_with_format(
            row,
            4,
            display_status_name(record.attendance_status, &status_names),
            &content_format,
        )?;
        worksheet.write_with_format(row, 5, record.remark.as_deref().unwrap_or_default(), &remark_format)?;
        let rollcall_at = to_excel_datetime(record.rollcall_at, &time_zone)?;
        worksheet.write_with_format(row, 6, &rollcall_at, &time_format)?;
    }

    widths.apply(worksheet)?;
    workbook.save(path).context("保存失败")?;
    // 导出是唯一带本地时区转换的路径
    info!(
        kind = "records",
        rows = records.len(),
        path = %path.display(),
        size_B = %path.metadata().map_or_else(|_| "获取失败".to_string(), |m| m.len().to_string()) ,
        elapsed_ms = started.elapsed().as_millis(),
        "历史记录导出完成"
    );

    Ok(())
}

/// UTC 瞬时点转 Excel 的本地墙钟时间,
/// Excel 的日期没有时区概念，写进去的是导出机器上的本地时间
fn to_excel_datetime(timestamp: jiff::Timestamp, time_zone: &TimeZone) -> anyhow::Result<ExcelDateTime> {
    let local = timestamp.to_zoned_datetime(time_zone.clone());
    let date = ExcelDateTime::from_ymd(local.year() as u16, local.month() as u8, local.day() as u8)?;
    Ok(date.and_hms(local.hour() as u16, local.minute() as u8, local.second() as u8)?)
}
