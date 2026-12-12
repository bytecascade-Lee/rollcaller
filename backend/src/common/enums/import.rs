use crate::common::entity::student::StudentTable;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use ts_rs::TS;

/// 导入清单中单行的处置结论
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum RowAction {
    /// 库中无此学号 -> 新增
    Insert,
    /// 库中有该学号且已删除、姓名一致 -> 恢复
    Restore,
    /// 库中有该学号且已删除、姓名不同，用户已批准覆写 -> 改名并恢复
    Overwrite,
    /// 库中有该学号且活跃、姓名一致，仅班级不同 -> 改班
    Reclass,
    /// 库中有该学号且活跃、姓名一致 -> 跳过
    Skip,
    /// 库中有该学号且已删除、姓名不同，用户选择保留原记录 -> 保持原样
    Retain,
    /// 库中有该学号且已删除、姓名不同，用户尚未决策
    Decide,
    /// 库中有该学号且活跃、姓名不同 -> 必须先到学生管理中处理
    Conflict,
    /// 源文件内同学号同姓名重复，已折叠到本组首行
    Duplicate,
    /// 源文件内同学号出现多个姓名，尚未裁决
    Divergent,
    /// 源文件内同学号出现多个姓名，本行姓名未被采纳
    Rejected,
    /// 学号为空，无法作为主键
    Invalid,
    /// 文件里的班级已归档，不能再分入学生
    ClassArchived,
}

impl RowAction {
    /// 某一行是否让整批导入无法进行
    ///
    /// 前端 `plan-meta.ts` 有一份同义表，两处必须同时改。
    /// 后端是权威，即使前端判错也不会写脏数据，只会拿到 [`ImportResult::Blocked`]。
    pub fn blocks(self) -> bool {
        matches!(
            self,
            Self::Decide | Self::Conflict | Self::Divergent | Self::Invalid | Self::ClassArchived
        )
    }

    /// 这一行是否对应库中已有的记录
    pub fn refers_to_existing(self) -> bool {
        matches!(
            self,
            Self::Restore | Self::Overwrite | Self::Reclass | Self::Skip | Self::Retain | Self::Decide | Self::Conflict
        )
    }
}

/// 文件里的班级列如何作用于这一行
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum ClassAction {
    /// 文件没给班级，新增学生归入默认班级
    Default,
    /// 文件没给班级，已有学生保持原班
    Keep,
    /// 文件给了，库里已有 -> 用这个 id
    Assign,
    /// 文件给了，库里没有 -> 自动新建
    Create,
}

/// 导入清单的一行
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanRow {
    /// 源文件中的行号，从 1 起，含被表头跳过的行，用户据此在 Excel 中定位
    pub row_no: usize,
    pub student_no: String,
    pub name: String,
    pub action: RowAction,
    /// 文件中的班级原名；未映射班级列或单元格为空时为 None
    pub class_name: Option<String>,
    /// 解析出的班级 id；`Create` 的班级在落库时才拿到 id
    pub class_id: Option<i64>,
    /// 班级列对本行的作用
    pub class_action: ClassAction,
    /// 库中该学号的记录；只有 [`Self::action`] 涉及已有记录时才有值
    pub existing: Option<StudentTable>,
    /// 被折叠或被否决时，指向本组被采纳的那一行
    pub duplicate_of: Option<usize>,
}

/// 同学号下的一个姓名候选
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NameCandidate {
    pub name: String,
    /// 该姓名出现的所有行号
    pub row_nos: Vec<usize>,
}

/// 源文件内同一学号出现多个姓名，需要用户裁决采纳哪一个
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NameConflict {
    pub student_no: String,
    /// 至少两项，按首次出现顺序
    pub candidates: Vec<NameCandidate>,
}

/// 一次导入的完整只读预检结果
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportPlan {
    /// 按源文件行序排列，覆盖每一行非空数据
    pub rows: Vec<PlanRow>,
    /// 待裁决的姓名分歧；非空即整批阻断
    pub name_conflicts: Vec<NameConflict>,
}

impl ImportPlan {
    /// 是否还有不能自动落地的行
    pub fn has_blockers(&self) -> bool {
        !self.name_conflicts.is_empty() || self.rows.iter().any(|row| row.action.blocks())
    }
}

/// 调用方已作出的选择，不包括系统可以自动判定的项
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportChoices {
    /// 学号 -> 是否覆写：`true` 用文件中姓名覆盖并恢复，`false` 保留库中已删除的记录
    #[serde(default)]
    pub overwrite: HashMap<String, bool>,
    /// 学号 -> 采纳的姓名：用于同名学号出现多个姓名时的裁决
    #[serde(default)]
    pub adopt: HashMap<String, String>,
}

/// 一次导入实际写入数据库的信息
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportOutcome {
    /// 新增的记录
    pub inserted: Vec<StudentTable>,
    /// 从软删除恢复的记录
    pub restored: Vec<StudentTable>,
    /// 改姓名后恢复的记录
    pub overwritten: Vec<StudentTable>,
    /// 仅在册学生的班级被改掉
    pub reclassed: Vec<StudentTable>,
    /// 本次自动新建的班级名
    pub classes_created: Vec<String>,
}

/// 导入命令的结果
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data")]
#[ts(export)]
pub enum ImportResult {
    /// 已写入全部可落地的行
    Imported(ImportOutcome),
    /// 计划里还有阻断项，需要用户继续裁决
    Blocked(ImportPlan),
}
