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
