use crate::common::entity::tag::{StudentsTagsTable, TagTable};
use rbatis::executor::Executor;
use rbatis::py_sql;
use rbatis::rbatis_codegen::IntoSql;
use rbatis::rbdc::ExecResult;
use rbs::Error;

/// 全部标签，按创建顺序
#[py_sql("SELECT * FROM tags ORDER BY id")]
pub async fn select_all(rb: &dyn Executor) -> Result<Vec<TagTable>, Error> {
    impled!()
}

#[py_sql("SELECT * FROM tags WHERE id = #{id}")]
pub async fn select_by_id(rb: &dyn Executor, id: i64) -> Result<Vec<TagTable>, Error> {
    impled!()
}

#[py_sql("SELECT * FROM tags WHERE id IN ${ids.sql()}")]
pub async fn select_by_ids(rb: &dyn Executor, ids: Vec<i64>) -> Result<Vec<TagTable>, Error> {
    impled!()
}

#[py_sql("SELECT * FROM tags WHERE name = #{name} COLLATE NOCASE")]
pub async fn select_by_name(rb: &dyn Executor, name: &str) -> Result<Vec<TagTable>, Error> {
    impled!()
}

#[py_sql("INSERT INTO tags (name, color) VALUES (#{name}, #{color})")]
pub async fn insert(rb: &dyn Executor, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 改名 + 改色
#[py_sql("UPDATE tags SET name = #{name}, color = #{color} WHERE id = #{id}")]
pub async fn update(rb: &dyn Executor, id: i64, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 删除标签，`students_tags` 由 `ON DELETE CASCADE` 一起清掉
#[py_sql("DELETE FROM tags WHERE id = #{id}")]
pub async fn delete(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}

/// 全部活跃学生的标签边
///
/// 不包括软删除的学生
#[py_sql(
    "
SELECT
    edge.student_id,
    edge.tag_id
FROM
    students_tags AS edge
JOIN students AS s ON s.id = edge.student_id
WHERE
    s.is_deleted = 0
ORDER BY
    edge.student_id,
    edge.tag_id
"
)]
pub async fn select_student_tags(rb: &dyn Executor) -> Result<Vec<StudentsTagsTable>, Error> {
    impled!()
}

/// 指定学生的标签边
///
/// 不包括软删除的学生
#[py_sql(
    "
SELECT
    edge.student_id,
    edge.tag_id
FROM
    students_tags AS edge
JOIN students AS s ON s.id = edge.student_id
WHERE
    edge.student_id IN ${ids.sql()}
    AND s.is_deleted = 0
ORDER BY
    edge.student_id,
    edge.tag_id
"
)]
pub async fn select_student_tags_by_students(rb: &dyn Executor, ids: Vec<i64>) -> Result<Vec<StudentsTagsTable>, Error> {
    impled!()
}

/// 给一批学生加上同一个标签
#[py_sql(
    "
INSERT OR IGNORE INTO students_tags (student_id, tag_id)
SELECT
    s.id,
    #{tag_id}
FROM
    students AS s
WHERE
    s.id IN ${ids.sql()}
    AND s.is_deleted = 0
"
)]
pub async fn attach_tag(rb: &dyn Executor, ids: Vec<i64>, tag_id: i64) -> Result<ExecResult, Error> {
    impled!()
}

/// 给一批学生摘掉一批标签；不存在的边不报错
#[py_sql("DELETE FROM students_tags WHERE tag_id IN ${tag_ids.sql()} AND student_id IN ${ids.sql()}")]
pub async fn detach_tags(rb: &dyn Executor, ids: Vec<i64>, tag_ids: Vec<i64>) -> Result<ExecResult, Error> {
    impled!()
}
