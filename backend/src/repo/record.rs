use crate::common::entity::record::RollcallRecord;
use rbatis::executor::Executor;
use rbatis::py_sql;
use rbatis::rbatis_codegen::IntoSql;
use rbatis::rbdc::ExecResult;

#[py_sql(
    "
SELECT
    rc.id,
    st.id AS student_id,
    st.student_no,
    rc.class_id,
    st.name,
    rc.attendance_status,
    rc.remark,
    rc.rollcall_at,
    rc.session_id
FROM
    records AS rc
JOIN students AS st ON st.id = rc.student_id
WHERE
    rc.is_deleted = 0
    AND st.is_deleted = 0
ORDER BY
    rc.rollcall_at DESC
"
)]
pub async fn select_all(rb: &dyn Executor) -> Result<Vec<RollcallRecord>, rbatis::Error> {
    impled!()
}

#[py_sql(
    "
SELECT
    rc.id,
    st.id AS student_id,
    st.student_no,
    rc.class_id,
    st.name,
    rc.attendance_status,
    rc.remark,
    rc.rollcall_at,
    rc.session_id
FROM
    records AS rc
JOIN students AS st ON st.id = rc.student_id
WHERE
    rc.id IN ${ids.sql()}
    AND rc.is_deleted = 0
    AND st.is_deleted = 0
"
)]
pub async fn select_by_ids(rb: &dyn Executor, ids: Vec<i64>) -> Result<Vec<RollcallRecord>, rbatis::Error> {
    impled!()
}

#[py_sql(
    "
SELECT
    rc.id,
    st.id AS student_id,
    st.student_no,
    rc.class_id,
    st.name,
    rc.attendance_status,
    rc.remark,
    rc.rollcall_at,
    rc.session_id
FROM
    records AS rc
JOIN students AS st ON st.id = rc.student_id
WHERE
    student_no IN ${student_nos.sql()}
    AND rc.is_deleted = 0
    AND st.is_deleted = 0
"
)]
pub async fn select_by_student_nos(
    rb: &dyn Executor,
    student_nos: Vec<String>,
) -> Result<Vec<RollcallRecord>, rbatis::Error> {
    impled!()
}

#[py_sql("UPDATE records SET attendance_status = #{attendance_status}, remark = #{remark} WHERE id IN ${ids.sql()}")]
pub async fn update(
    rb: &dyn Executor,
    ids: &Vec<i64>,
    attendance_status: i64,
    remark: &str,
) -> Result<ExecResult, rbatis::Error> {
    impled!()
}

#[py_sql("UPDATE records SET attendance_status = #{attendance_status} WHERE id IN ${ids.sql()}")]
pub async fn update_attendance_status(
    rb: &dyn Executor,
    ids: &Vec<i64>,
    attendance_status: i64,
) -> Result<ExecResult, rbatis::Error> {
    impled!()
}

#[py_sql("UPDATE records SET remark = #{remark} WHERE id IN ${ids.sql()}")]
pub async fn update_remark(rb: &dyn Executor, ids: &Vec<i64>, remark: &str) -> Result<ExecResult, rbatis::Error> {
    impled!()
}
