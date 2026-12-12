use crate::common::entity::attendance_status::AttendanceStatus;
use rbatis::executor::Executor;
use rbatis::py_sql;
use rbatis::rbdc::ExecResult;
use rbs::Error;

/// 全部出勤状态，未删除在前
#[py_sql("SELECT * FROM attendance_statuses ORDER BY is_deleted, id")]
pub async fn select_all(rb: &dyn Executor) -> Result<Vec<AttendanceStatus>, Error> {
    impled!()
}

#[py_sql("SELECT * FROM attendance_statuses WHERE id = #{id}")]
pub async fn select_by_id(rb: &dyn Executor, id: i64) -> Result<Vec<AttendanceStatus>, Error> {
    impled!()
}

/// 按名称查找，含已删除；重名判断需要覆盖全部存量
#[py_sql("SELECT * FROM attendance_statuses WHERE name = #{name} COLLATE NOCASE")]
pub async fn select_by_name(rb: &dyn Executor, name: &str) -> Result<Vec<AttendanceStatus>, Error> {
    impled!()
}

#[py_sql("INSERT INTO attendance_statuses (name, color) VALUES (#{name}, #{color})")]
pub async fn insert(rb: &dyn Executor, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE attendance_statuses SET name = #{name}, color = #{color} WHERE id = #{id}")]
pub async fn update(rb: &dyn Executor, id: i64, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE attendance_statuses SET is_deleted = 1 WHERE id = #{id} AND is_deleted = 0")]
pub async fn delete(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}

#[py_sql("UPDATE attendance_statuses SET is_deleted = 0 WHERE id = #{id} AND is_deleted = 1")]
pub async fn restore(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}
