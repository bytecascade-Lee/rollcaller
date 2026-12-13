use crate::common::entity::class::{ClassTable, DEFAULT_CLASS_DISPLAY_NAME, DEFAULT_CLASS_ID, DEFAULT_CLASS_NAME};
use crate::common::entity::student::StudentTable;
use crate::common::enums::import::{
    ClassAction, ImportChoices, ImportPlan, NameCandidate, NameConflict, PlanRow, RowAction,
};
use std::collections::HashMap;

/// 源文件的一行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRow {
    pub row_no: usize,
    pub student_no: String,
    pub name: String,
    /// 文件里的班级列；未映射班级列或单元格为空时为 None
    pub class_name: Option<String>,
}

impl SourceRow {
    pub fn new(row_no: usize, student_no: &str, name: &str) -> Self {
        Self {
            row_no,
            student_no: student_no.to_string(),
            name: name.to_string(),
            class_name: None,
        }
    }

    pub fn with_class(mut self, class_name: Option<&str>) -> Self {
        self.class_name = class_name.map(str::trim).filter(|name| !name.is_empty()).map(str::to_string);
        self
    }
}

/// 把源文件的行判成一份导入计划
///
/// # 判定顺序
///
/// 1. **按学号分组**：学号是主键，同一学号的多行必须一起看，否则无从判断谁该留下。
/// 2. **学号为空** -> [`RowAction::Invalid`]，交回给用户补 Excel。
/// 3. **组内姓名收敛**：
///    - 全部同名 -> 首行代表本组，其余折叠为 [`RowAction::Duplicate`]；
///    - 出现多个姓名 -> 先看 [`ImportChoices::adopt`] 是否已裁决，未裁决则整组挂
///      [`RowAction::Divergent`] 并记入 [`ImportPlan::name_conflicts`]。
/// 4. **代表行与库比对**：由 [`classify_one`] 定夺新增 / 恢复 / 覆写 / 改班 / 跳过 / 保留 / 待决 / 占用。
///
/// 不带班级表的重载只给单元测试用；真实导入走 [`build_plan_with_classes`]。
#[cfg(test)]
pub fn build_plan(rows: &[SourceRow], existing: &[StudentTable], choices: &ImportChoices) -> ImportPlan {
    build_plan_with_classes(rows, existing, choices, &[])
}

pub fn build_plan_with_classes(
    rows: &[SourceRow],
    existing: &[StudentTable],
    choices: &ImportChoices,
    classes: &[ClassTable],
) -> ImportPlan {
    // 库中记录按学号索引：students.student_no 上有唯一约束，最多一条
    let by_student_no: HashMap<&str, &StudentTable> = existing.iter().map(|row| (row.student_no.as_str(), row)).collect();

    // 文件内按学号分组，同时记住首次出现的顺序
    let mut groups: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut order: Vec<&str> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let student_no = row.student_no.as_str();
        groups
            .entry(student_no)
            .or_insert_with(|| {
                order.push(student_no);
                Vec::new()
            })
            .push(index);
    }

    let mut plan_rows: Vec<PlanRow> = Vec::with_capacity(rows.len());
    let mut name_conflicts: Vec<NameConflict> = Vec::new();

    for student_no in order {
        let indices = &groups[student_no];

        // 学号为空：需要用户补全
        if student_no.is_empty() {
            for &index in indices {
                let class = resolve_class(rows[index].class_name.as_deref(), None, classes);
                plan_rows.push(plan_row(&rows[index], RowAction::Invalid, class, None, None));
            }
            continue;
        }

        // 组内姓名按首次出现顺序收敛
        let mut names: Vec<&str> = Vec::new();
        for &index in indices {
            let name = rows[index].name.as_str();
            if !names.contains(&name) {
                names.push(name);
            }
        }

        // 代表行：单一姓名取组内首行；多姓名取用户裁决的那个姓名在本组的首行
        let representative = if names.len() == 1 {
            Some(indices[0])
        } else {
            choices
                .adopt
                .get(student_no)
                .and_then(|chosen| indices.iter().copied().find(|&index| rows[index].name == *chosen))
        };

        // 多姓名且尚未裁决：整组挂起，等用户选，同时把候选姓名交给前端
        let Some(representative) = representative else {
            for &index in indices {
                let class = resolve_class(rows[index].class_name.as_deref(), None, classes);
                plan_rows.push(plan_row(&rows[index], RowAction::Divergent, class, None, None));
            }
            name_conflicts.push(NameConflict {
                student_no: student_no.to_string(),
                candidates: names
                    .iter()
                    .map(|name| NameCandidate {
                        name: (*name).to_string(),
                        row_nos: indices
                            .iter()
                            .filter(|&&i| rows[i].name == *name)
                            .map(|&i| rows[i].row_no)
                            .collect(),
                    })
                    .collect(),
            });
            continue;
        };

        let existing_ref = by_student_no.get(student_no).copied();
        let class = resolve_class(rows[representative].class_name.as_deref(), existing_ref, classes);
        let adopted = rows[representative].name.as_str();
        let action = classify_one(existing_ref, adopted, choices.overwrite.get(student_no).copied(), &class);
        let existing = existing_ref.filter(|_| action.refers_to_existing()).map(|row| (*row).clone());

        for &index in indices {
            let row = &rows[index];
            if index == representative {
                plan_rows.push(plan_row(row, action, class, existing.clone(), None));
            } else if row.name == adopted {
                // 同一人重复列出，折叠以代表行为准
                plan_rows.push(plan_row(
                    row,
                    RowAction::Duplicate,
                    class,
                    None,
                    Some(rows[representative].row_no),
                ));
            } else {
                // 用户采纳了别的姓名，本行的姓名被否决
                plan_rows.push(plan_row(
                    row,
                    RowAction::Rejected,
                    class,
                    None,
                    Some(rows[representative].row_no),
                ));
            }
        }
    }

    // 分组打乱了源文件行序，需要按照行号复原
    plan_rows.sort_by_key(|row| row.row_no);

    ImportPlan {
        rows: plan_rows,
        name_conflicts,
    }
}

/// 班级列对这行的处置
#[derive(Clone, Copy)]
struct ClassResolution {
    action: ClassAction,
    id: Option<i64>,
    archived: bool,
}

/// 把文件名解析成班级动作；默认班级的展示名与哨兵名都指向 id 0
fn resolve_class(class_name: Option<&str>, existing: Option<&StudentTable>, classes: &[ClassTable]) -> ClassResolution {
    let Some(name) = class_name else {
        return ClassResolution {
            action: if existing.is_some() {
                ClassAction::Keep
            } else {
                ClassAction::Default
            },
            id: existing.map(|row| row.class_id),
            archived: false,
        };
    };

    if name.eq_ignore_ascii_case(DEFAULT_CLASS_DISPLAY_NAME) || name.eq_ignore_ascii_case(DEFAULT_CLASS_NAME) {
        let keep = existing.is_some_and(|row| row.class_id == DEFAULT_CLASS_ID);
        return ClassResolution {
            action: if keep { ClassAction::Keep } else { ClassAction::Assign },
            id: Some(DEFAULT_CLASS_ID),
            archived: false,
        };
    }

    if let Some(row) = existing
        && classes
            .iter()
            .any(|class| class.id == row.class_id && !class.is_archived && class.name.eq_ignore_ascii_case(name))
    {
        return ClassResolution {
            action: ClassAction::Keep,
            id: Some(row.class_id),
            archived: false,
        };
    }

    if let Some(class) = classes
        .iter()
        .find(|class| !class.is_archived && class.name.eq_ignore_ascii_case(name))
    {
        return ClassResolution {
            action: ClassAction::Assign,
            id: Some(class.id),
            archived: false,
        };
    }

    if classes
        .iter()
        .any(|class| class.is_archived && class.name.eq_ignore_ascii_case(name))
    {
        return ClassResolution {
            action: ClassAction::Keep,
            id: None,
            archived: true,
        };
    }

    ClassResolution {
        action: ClassAction::Create,
        id: None,
        archived: false,
    }
}

/// 单条代表行与数据库中记录的比对，此处决定"同名是否为同一个人"
fn classify_one(existing: Option<&StudentTable>, name: &str, overwrite: Option<bool>, class: &ClassResolution) -> RowAction {
    if class.archived {
        return RowAction::ClassArchived;
    }

    match existing {
        // 库里没有这个学号 -> 纯新增
        None => RowAction::Insert,
        // 活跃记录：姓名一致时只在班级变化时改班，异名必须用户处理
        Some(row) if !row.is_deleted => {
            if row.name != name {
                RowAction::Conflict
            } else if class.action == ClassAction::Keep {
                RowAction::Skip
            } else {
                RowAction::Reclass
            }
        }
        // 已删除记录：同名视为同一个人（自动恢复），异名必须用户处理
        Some(row) => {
            if row.name == name {
                RowAction::Restore
            } else {
                match overwrite {
                    Some(true) => RowAction::Overwrite,
                    Some(false) => RowAction::Retain,
                    None => RowAction::Decide,
                }
            }
        }
    }
}

fn plan_row(
    source: &SourceRow,
    action: RowAction,
    class: ClassResolution,
    existing: Option<StudentTable>,
    duplicate_of: Option<usize>,
) -> PlanRow {
    PlanRow {
        row_no: source.row_no,
        student_no: source.student_no.clone(),
        name: source.name.clone(),
        action,
        class_name: source.class_name.clone(),
        class_id: class.id,
        class_action: class.action,
        existing,
        duplicate_of,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::{ClassTable, DEFAULT_CLASS_ID};

    fn existing_row(id: i64, student_no: &str, name: &str, is_deleted: bool) -> StudentTable {
        let now: jiff::Timestamp = "2026-01-01T00:00:00.000Z".parse().expect("时间常量应可解析");
        StudentTable {
            id,
            student_no: student_no.to_string(),
            class_id: DEFAULT_CLASS_ID,
            name: name.to_string(),
            created_at: now,
            updated_at: now,
            is_deleted,
            deleted_at: if is_deleted { Some(now) } else { None },
        }
    }

    fn source(row_no: usize, student_no: &str, name: &str) -> SourceRow {
        SourceRow::new(row_no, student_no, name)
    }

    fn actions(plan: &ImportPlan) -> Vec<RowAction> {
        plan.rows.iter().map(|row| row.action).collect()
    }

    #[test]
    fn inserts_unknown_student_no() {
        let plan = build_plan(&[source(2, "2024001", "张三")], &[], &ImportChoices::default());
        assert_eq!(actions(&plan), vec![RowAction::Insert]);
        assert!(!plan.has_blockers());
        assert!(plan.rows[0].existing.is_none());
    }

    /// 规则一：学号姓名与库中活跃记录完全一致 -> 跳过，不再阻断整批
    #[test]
    fn skips_active_record_with_identical_name() {
        let existing = vec![existing_row(1, "2024001", "张三", false)];
        let plan = build_plan(&[source(2, "2024001", "张三")], &existing, &ImportChoices::default());

        assert_eq!(actions(&plan), vec![RowAction::Skip]);
        assert!(!plan.has_blockers());
        assert_eq!(plan.rows[0].existing.as_ref().expect("跳过行要带库中记录").id, 1);
    }

    /// 活跃但异名
    #[test]
    fn blocks_on_active_record_with_other_name() {
        let existing = vec![existing_row(1, "2024001", "张三", false)];
        let plan = build_plan(&[source(2, "2024001", "李四")], &existing, &ImportChoices::default());

        assert_eq!(actions(&plan), vec![RowAction::Conflict]);
        assert!(plan.has_blockers());
    }

    #[test]
    fn restores_deleted_record_with_identical_name() {
        let existing = vec![existing_row(1, "2024001", "张三", true)];
        let plan = build_plan(&[source(2, "2024001", "张三")], &existing, &ImportChoices::default());

        assert_eq!(actions(&plan), vec![RowAction::Restore]);
        assert!(!plan.has_blockers());
    }

    #[test]
    fn decides_deleted_record_with_other_name() {
        let existing = vec![existing_row(1, "2024001", "张三", true)];

        let plan = build_plan(&[source(2, "2024001", "李四")], &existing, &ImportChoices::default());
        assert_eq!(actions(&plan), vec![RowAction::Decide]);
        assert!(plan.has_blockers());

        let mut choices = ImportChoices::default();
        choices.overwrite.insert("2024001".to_string(), true);
        let plan = build_plan(&[source(2, "2024001", "李四")], &existing, &choices);
        assert_eq!(actions(&plan), vec![RowAction::Overwrite]);
        assert!(!plan.has_blockers());

        let mut choices = ImportChoices::default();
        choices.overwrite.insert("2024001".to_string(), false);
        let plan = build_plan(&[source(2, "2024001", "李四")], &existing, &choices);
        assert_eq!(actions(&plan), vec![RowAction::Retain]);
        assert!(!plan.has_blockers());
    }

    /// 规则二：同学号同姓名重复 -> 折叠到首行，其余标记重复
    #[test]
    fn folds_identical_duplicate_rows() {
        let rows = vec![
            source(2, "2024001", "张三"),
            source(5, "2024001", "张三"),
            source(9, "2024001", "张三"),
        ];
        let plan = build_plan(&rows, &[], &ImportChoices::default());

        assert_eq!(
            actions(&plan),
            vec![RowAction::Insert, RowAction::Duplicate, RowAction::Duplicate]
        );
        assert!(!plan.has_blockers());
        assert_eq!(plan.rows[1].duplicate_of, Some(2));
        assert_eq!(plan.rows[2].duplicate_of, Some(2));
    }

    /// 同学号异名：未裁决时整批挂起并交出候选，裁决后按采纳的姓名走
    #[test]
    fn holds_divergent_names_until_adopted() {
        let rows = vec![
            source(2, "2024001", "张三"),
            source(3, "2024001", "李四"),
            source(4, "2024001", "王五"),
        ];

        let plan = build_plan(&rows, &[], &ImportChoices::default());
        assert_eq!(
            actions(&plan),
            vec![RowAction::Divergent, RowAction::Divergent, RowAction::Divergent]
        );
        assert!(plan.has_blockers());
        assert_eq!(plan.name_conflicts.len(), 1);
        let conflict = &plan.name_conflicts[0];
        assert_eq!(conflict.student_no, "2024001");
        let names: Vec<&str> = conflict.candidates.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["张三", "李四", "王五"]);
        assert_eq!(conflict.candidates[1].row_nos, vec![3]);

        let mut choices = ImportChoices::default();
        choices.adopt.insert("2024001".to_string(), "李四".to_string());
        let plan = build_plan(&rows, &[], &choices);
        assert_eq!(
            actions(&plan),
            vec![RowAction::Rejected, RowAction::Insert, RowAction::Rejected]
        );
        assert!(!plan.has_blockers());
        assert!(plan.name_conflicts.is_empty());
        // 被否决的行指向被采纳的那一行
        assert_eq!(plan.rows[0].duplicate_of, Some(3));
        assert_eq!(plan.rows[2].duplicate_of, Some(3));
    }

    /// 采纳的姓名在裁决之后又被改掉：视为未裁决处理
    #[test]
    fn ignores_unknown_adopted_name() {
        let rows = vec![source(2, "2024001", "张三"), source(3, "2024001", "李四")];
        let mut choices = ImportChoices::default();
        choices.adopt.insert("2024001".to_string(), "赵六".to_string());

        let plan = build_plan(&rows, &[], &choices);
        assert_eq!(actions(&plan), vec![RowAction::Divergent, RowAction::Divergent]);
        assert_eq!(plan.name_conflicts.len(), 1);
    }

    #[test]
    fn marks_empty_student_no_invalid() {
        let rows = vec![source(2, "", "张三"), source(3, "2024002", "李四")];
        let plan = build_plan(&rows, &[], &ImportChoices::default());

        assert_eq!(actions(&plan), vec![RowAction::Invalid, RowAction::Insert]);
        assert!(plan.has_blockers());
    }

    /// 分组会打乱顺序，清单必须按源文件行号还原
    #[test]
    fn keeps_source_row_order() {
        let rows = vec![
            source(2, "2024002", "李四"),
            source(3, "2024001", "张三"),
            source(4, "2024002", "李四"),
        ];
        let plan = build_plan(&rows, &[], &ImportChoices::default());

        let row_nos: Vec<usize> = plan.rows.iter().map(|row| row.row_no).collect();
        assert_eq!(row_nos, vec![2, 3, 4]);
        assert_eq!(
            actions(&plan),
            vec![RowAction::Insert, RowAction::Insert, RowAction::Duplicate]
        );
    }

    fn class_row(id: i64, name: &str, is_archived: bool) -> ClassTable {
        let now: jiff::Timestamp = "2026-01-01T00:00:00.000Z".parse().expect("时间常量应可解析");
        ClassTable {
            id,
            name: name.to_string(),
            color: "#eb5050".to_string(),
            created_at: now,
            is_archived,
            archived_at: is_archived.then_some(now),
        }
    }

    /// 文件指向已归档班级时整批阻断，不能悄悄落默认班
    #[test]
    fn blocks_archived_class() {
        let classes = vec![
            class_row(DEFAULT_CLASS_ID, DEFAULT_CLASS_NAME, false),
            class_row(1, "旧班", true),
        ];
        let rows = vec![source(2, "2024001", "张三").with_class(Some("旧班"))];
        let plan = build_plan_with_classes(&rows, &[], &ImportChoices::default(), &classes);

        assert_eq!(actions(&plan), vec![RowAction::ClassArchived]);
        assert!(plan.has_blockers());
    }

    /// 导出里的默认班级展示名要能导回默认班级，而不是新建一个同名班
    #[test]
    fn maps_default_display_name_to_default_class() {
        let classes = vec![class_row(DEFAULT_CLASS_ID, DEFAULT_CLASS_NAME, false)];
        let rows = vec![source(2, "2024001", "张三").with_class(Some(DEFAULT_CLASS_DISPLAY_NAME))];
        let plan = build_plan_with_classes(&rows, &[], &ImportChoices::default(), &classes);

        assert_eq!(plan.rows[0].action, RowAction::Insert);
        assert_eq!(plan.rows[0].class_action, ClassAction::Assign);
        assert_eq!(plan.rows[0].class_id, Some(DEFAULT_CLASS_ID));
    }

    /// 纯新增与待决混在一批：存在待决即整批阻断
    #[test]
    fn any_blocker_blocks_whole_plan() {
        let existing = vec![existing_row(1, "2024009", "张三", true)];
        let rows = vec![source(2, "2024001", "李四"), source(3, "2024009", "王五")];
        let plan = build_plan(&rows, &existing, &ImportChoices::default());

        assert_eq!(actions(&plan), vec![RowAction::Insert, RowAction::Decide]);
        assert!(plan.has_blockers());
    }
}
