use crate::common::entity::class::ClassTable;
use rbatis::executor::Executor;
use rbatis::py_sql;
use rbatis::rbdc::ExecResult;
use rbs::Error;

/// 全部班级
///
/// 未归档在前，然后按照 `id` 排序
#[py_sql("SELECT * FROM classes ORDER BY is_archived, id")]
pub async fn select_all(rb: &dyn Executor) -> Result<Vec<ClassTable>, Error> {
    impled!()
}

#[py_sql("SELECT * FROM classes WHERE id = #{id}")]
pub async fn select_by_id(rb: &dyn Executor, id: i64) -> Result<Vec<ClassTable>, Error> {
    impled!()
}

/// 按照名字查找未归档班级，用于重名校验
#[py_sql("SELECT * FROM classes WHERE name = #{name} COLLATE NOCASE AND is_archived = 0")]
pub async fn select_by_name(rb: &dyn Executor, name: &str) -> Result<Vec<ClassTable>, Error> {
    impled!()
}

#[py_sql("INSERT INTO classes (name, color) VALUES (#{name}, #{color})")]
pub async fn insert(rb: &dyn Executor, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 改名
#[py_sql("UPDATE classes SET name = #{name} WHERE id = #{id}")]
pub async fn update_name(rb: &dyn Executor, id: i64, name: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 改色
#[py_sql("UPDATE classes SET color = #{color} WHERE id = #{id}")]
pub async fn update_color(rb: &dyn Executor, id: i64, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 改名 + 改色
#[py_sql("UPDATE classes SET name = #{name}, color = #{color} WHERE id = #{id}")]
pub async fn update(rb: &dyn Executor, id: i64, name: &str, color: &str) -> Result<ExecResult, Error> {
    impled!()
}

/// 归档
#[py_sql("UPDATE classes SET is_archived = 1 WHERE id = #{id}")]
pub async fn archive(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}

/// 恢复归档班级
#[py_sql("UPDATE classes SET is_archived = 0 WHERE id = #{id} AND is_archived = 1")]
pub async fn restore(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}

/// 删除
#[py_sql("DELETE FROM classes WHERE id = #{id}")]
pub async fn delete(rb: &dyn Executor, id: i64) -> Result<ExecResult, Error> {
    impled!()
}

/// 该班学生总数，含已软删除
#[py_sql("SELECT COUNT(*) FROM students WHERE class_id = #{id}")]
pub async fn count_students(rb: &dyn Executor, id: i64) -> Result<i64, Error> {
    impled!()
}

/// 该班已软删除的学生数
#[py_sql("SELECT COUNT(*) FROM students WHERE class_id = #{id} AND is_deleted = 1")]
pub async fn count_deleted_students(rb: &dyn Executor, id: i64) -> Result<i64, Error> {
    impled!()
}

/// 该班活跃学生数
#[py_sql("SELECT COUNT(*) FROM students WHERE class_id = #{id} AND is_deleted = 0")]
pub async fn count_active_students(rb: &dyn Executor, id: i64) -> Result<i64, Error> {
    impled!()
}

/// 该班点名记录数
#[py_sql("SELECT COUNT(*) FROM records WHERE class_id = #{id}")]
pub async fn count_records(rb: &dyn Executor, id: i64) -> Result<i64, Error> {
    impled!()
}
