use crate::common::entity::rollcall::RosterEntry;
use rbatis::executor::Executor;
use rbatis::py_sql;
use rbatis::rbatis_codegen::IntoSql;
use rbatis::rbdc::ExecResult;
use rbs::Error;

#[py_sql("UPDATE students SET student_no = #{student_no}, class_id = #{class_id}, name = #{name} WHERE id = #{id}")]
pub async fn update(rb: &dyn Executor, id: i64, student_no: &str, class_id: i64, name: &str) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE students SET class_id = #{class_id} WHERE id IN ${ids.sql()}")]
pub async fn update_class(rb: &dyn Executor, ids: Vec<i64>, class_id: i64) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE students SET name = #{name} WHERE id = #{id}")]
pub async fn update_name(rb: &dyn Executor, id: i64, name: &str) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE students SET is_deleted = 1 WHERE id IN ${ids.sql()}")]
pub async fn delete(rb: &dyn Executor, ids: Vec<i64>) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE students SET is_deleted = 0 WHERE id IN ${ids.sql()}")]
pub async fn restore(rb: &dyn Executor, ids: Vec<i64>) -> Result<ExecResult, Error> {
    impled!()
}

/// 点名名册：只按班级
///
/// 已软删除的学生不进候选池；班级由调用方保证至少一个。
#[py_sql(
    "
SELECT
    s.id,
    s.student_no,
    s.name,
    s.class_id
FROM
    students AS s
WHERE
    s.is_deleted = 0
    AND s.class_id IN ${class_ids.sql()}
ORDER BY
    s.id
"
)]
pub async fn select_roster_by_classes(rb: &dyn Executor, class_ids: Vec<i64>) -> Result<Vec<RosterEntry>, Error> {
    impled!()
}

/// 点名名册：班级 + 标签 AND
///
/// 标签是 AND 语义：命中数必须等于去重后的标签个数。调用方负责去重并传入
/// `tag_ids` 的非空列表；`tag_count` 与 `tag_ids.len()` 必须一致。
#[py_sql(
    "
SELECT
    s.id,
    s.student_no,
    s.name,
    s.class_id
FROM
    students AS s
WHERE
    s.is_deleted = 0
    AND s.class_id IN ${class_ids.sql()}
    AND (
        SELECT COUNT(DISTINCT st.tag_id)
        FROM students_tags AS st
        WHERE st.student_id = s.id
          AND st.tag_id IN ${tag_ids.sql()}
    ) = #{tag_count}
ORDER BY
    s.id
"
)]
pub async fn select_roster_by_classes_and_all_tags(
    rb: &dyn Executor,
    class_ids: Vec<i64>,
    tag_ids: Vec<i64>,
    tag_count: i64,
) -> Result<Vec<RosterEntry>, Error> {
    impled!()
}
