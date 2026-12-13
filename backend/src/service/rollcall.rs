use crate::common::entity::record::Record;
use crate::common::entity::rollcall::{DrawOutcome, DrawRequest, RollcallRoster, RollcallScope, RosterEntry};
use crate::repo::student;
use crate::service::record;
use crate::state::rollcall::RollcallState;
use crate::util::ids::unique;
use anyhow::{Context, bail};
use rand::seq::IndexedRandom;
use rbatis::RBatis;
use rbatis::executor::Executor;
use std::collections::{HashMap, HashSet};
use tracing::{debug, info};

/// 校验并规范化范围：班级至少一个，标签去重
fn normalize(scope: &RollcallScope) -> anyhow::Result<(Vec<i64>, Vec<i64>)> {
    if scope.class_ids.is_empty() {
        bail!("未选择班级");
    }
    Ok((unique(scope.class_ids.iter().copied()), unique(scope.tag_ids.iter().copied())))
}

/// 范围名册；标签空走单查询，非空走 AND 查询
async fn roster_rows(rb: &dyn Executor, scope: &RollcallScope) -> anyhow::Result<Vec<RosterEntry>> {
    let (class_ids, tag_ids) = normalize(scope)?;
    if tag_ids.is_empty() {
        return Ok(student::select_roster_by_classes(rb, class_ids).await?);
    }
    let tag_count = tag_ids.len() as i64;
    Ok(student::select_roster_by_classes_and_all_tags(rb, class_ids, tag_ids, tag_count).await?)
}

/// 当前名册里还没被点到的学生
///
/// 判定依据始终是「这次查询得到的名册」逐条对照计数，而不是拿「已点数量」和
/// 「总人数」比较：切换班级/标签后名册本身已经变了，数量比较会得出错误结论。
fn uncalled<'a>(roster: &'a [RosterEntry], called: &HashMap<i64, u32>) -> Vec<&'a RosterEntry> {
    roster
        .iter()
        .filter(|entry| called.get(&entry.id).copied().unwrap_or(0) == 0)
        .collect()
}

/// 本次启动内从未被点到的人数
fn remaining(roster: &[RosterEntry], called: &HashMap<i64, u32>) -> usize {
    uncalled(roster, called).len()
}

/// 查询范围名册与剩余人数
pub async fn roster(rb: &RBatis, scope: &RollcallScope, state: &RollcallState) -> anyhow::Result<RollcallRoster> {
    let entries = roster_rows(rb, scope).await?;
    let remaining = remaining(&entries, &state.snapshot());
    Ok(RollcallRoster {
        total: entries.len(),
        remaining,
        entries,
    })
}

/// 选人 + 落库 + 计数
///
/// 顺序固定为「先落库、后计数」：插入失败时计数不变，不会出现「没点到却算已点」。
pub async fn draw(rb: &RBatis, req: &DrawRequest, state: &RollcallState) -> anyhow::Result<DrawOutcome> {
    // 同一次启动只允许一个 draw 走完「查名册 → 选人 → 落库 → 计数」
    let _guard = state.try_begin().context("点名正在进行，请稍候")?;

    let roster = roster_rows(rb, &req.scope).await?;
    if roster.is_empty() {
        return Ok(DrawOutcome::Empty);
    }

    let called = state.snapshot();
    let candidates: Vec<&RosterEntry> = if req.allow_repetition {
        roster.iter().collect()
    } else {
        uncalled(&roster, &called)
    };
    if candidates.is_empty() {
        return Ok(DrawOutcome::Exhausted { total: roster.len() });
    }

    let winner = candidates
        .choose(&mut rand::rng())
        .expect("候选列表已确认非空，随机选人不应失败");
    let record = Record {
        id: None,
        student_id: winner.id,
        // 点名那一刻该生所在班级，由名册带出；前端不再参与
        class_id: winner.class_id,
        attendance_status: req.attendance_status,
        remark: None,
        rollcall_at: jiff::Timestamp::now(),
        session_id: req.session_id.clone(),
    };
    let created = record::create(rb, record).await?;
    state.bump(winner.id);

    let remaining = remaining(&roster, &state.snapshot());
    debug!(
        student_id = winner.id,
        remaining,
        allow_repetition = req.allow_repetition,
        "点名完成"
    );
    Ok(DrawOutcome::Picked {
        record: created,
        remaining,
    })
}

/// 重置已点名单：只清当前范围的学生
///
/// 不清空全局计数，否则「先点 A 班、再点 B 班、再回 A 班」会把 B 班的进度一起清掉。
pub async fn reset_called(rb: &RBatis, scope: &RollcallScope, state: &RollcallState) -> anyhow::Result<()> {
    let entries = roster_rows(rb, scope).await?;
    let ids: HashSet<i64> = entries.into_iter().map(|entry| entry.id).collect();
    let removed = state.reset(&ids);
    info!(removed, "重置已点名单");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::entity::class::DEFAULT_CLASS_ID;
    use crate::common::entity::student::Student;
    use crate::common::enums::student::StudentSingleCreateResult;
    use crate::database::pool::fixture;
    use crate::service::{class, tag};

    fn run<T>(future: impl Future<Output = T>) -> T {
        tauri::async_runtime::block_on(future)
    }

    fn seed_student(fx: &fixture::Fixture, student_no: &str, name: &str, class_id: i64) -> i64 {
        match run(crate::service::student::create(
            fx,
            Student::new(student_no, name, class_id),
            None,
        ))
        .expect("种子学生应创建成功")
        {
            StudentSingleCreateResult::Insert(row) => row.id,
            other => panic!("种子学生应走 Insert，实际 {other:?}"),
        }
    }

    fn scope(class_ids: Vec<i64>) -> RollcallScope {
        RollcallScope {
            class_ids,
            tag_ids: Vec::new(),
        }
    }

    fn request(scope: RollcallScope, allow_repetition: bool) -> DrawRequest {
        DrawRequest {
            scope,
            session_id: "session-test".to_string(),
            allow_repetition,
            // V60 种子里的「出勤」
            attendance_status: 2,
        }
    }

    fn picked_id(outcome: DrawOutcome) -> i64 {
        match outcome {
            DrawOutcome::Picked { record, .. } => record.student_id,
            other => panic!("应点到人，实际 {other:?}"),
        }
    }

    fn count_records(fx: &fixture::Fixture) -> i64 {
        run(async { fx.exec_decode("SELECT COUNT(*) FROM records", vec![]).await.unwrap() })
    }

    #[test]
    fn roster_filters_by_class_and_tags() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建 A 班");
        let class_b = run(class::create(&fx, "B 班", "#000000")).expect("建 B 班");
        let first = seed_student(&fx, "2024001", "张三", class_a.id);
        let second = seed_student(&fx, "2024002", "李四", class_b.id);
        let third = seed_student(&fx, "2024003", "王五", class_a.id);

        let tag_one = run(tag::create(&fx, "三好学生", "#000000")).expect("建标签");
        let tag_two = run(tag::create(&fx, "组长", "#000000")).expect("建标签");
        run(tag::apply(&fx, vec![first, third], vec![tag_one.id], Vec::new())).expect("打标签");
        run(tag::apply(&fx, vec![third], vec![tag_two.id], Vec::new())).expect("打第二个标签");

        let state = RollcallState::default();

        let all = run(roster(&fx, &scope(vec![class_a.id, class_b.id]), &state)).expect("查名册");
        assert_eq!(all.total, 3);

        let only_a = run(roster(&fx, &scope(vec![class_a.id]), &state)).expect("查 A 班");
        assert_eq!(only_a.total, 2);
        assert_eq!(only_a.remaining, 2);

        let mut tagged = scope(vec![class_a.id, class_b.id]);
        tagged.tag_ids = vec![tag_one.id];
        let by_one_tag = run(roster(&fx, &tagged, &state)).expect("按单标签查名册");
        assert_eq!(
            by_one_tag.entries.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            vec![first, third]
        );

        tagged.tag_ids = vec![tag_one.id, tag_two.id];
        let by_all_tags = run(roster(&fx, &tagged, &state)).expect("按标签 AND 查名册");
        assert_eq!(
            by_all_tags.entries.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            vec![third]
        );
        assert_ne!(by_all_tags.entries[0].id, second);

        // 软删除的学生不进候选池
        run(crate::service::student::delete(&fx, vec![first])).expect("软删除学生");
        let after_delete = run(roster(&fx, &scope(vec![class_a.id]), &state)).expect("再查 A 班");
        assert_eq!(
            after_delete.entries.iter().map(|entry| entry.id).collect::<Vec<_>>(),
            vec![third]
        );
    }

    #[test]
    fn draw_uses_student_class_and_never_repeats() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建班");
        let first = seed_student(&fx, "2024001", "张三", class_a.id);
        let second = seed_student(&fx, "2024002", "李四", class_a.id);
        let state = RollcallState::default();
        let draw_scope = scope(vec![class_a.id]);

        let one = run(draw(&fx, &request(draw_scope.clone(), false), &state)).expect("第一次点名");
        let two = run(draw(&fx, &request(draw_scope.clone(), false), &state)).expect("第二次点名");
        let ids = [picked_id(one), picked_id(two)];
        assert!(ids.contains(&first) && ids.contains(&second), "两次应点到不同学生: {ids:?}");

        let exhausted = run(draw(&fx, &request(draw_scope.clone(), false), &state)).expect("第三次点名");
        assert!(matches!(exhausted, DrawOutcome::Exhausted { total: 2 }), "{exhausted:?}");
        assert_eq!(count_records(&fx), 2, "抽空不应再写记录");

        let records = run(crate::service::record::list_all(&fx)).expect("查记录");
        assert!(records.iter().all(|record| record.class_id == class_a.id));
    }

    #[test]
    fn allow_repetition_can_pick_the_same_student() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建班");
        let only = seed_student(&fx, "2024001", "张三", class_a.id);
        let state = RollcallState::default();
        let draw_scope = scope(vec![class_a.id]);

        for _ in 0..3 {
            let outcome = run(draw(&fx, &request(draw_scope.clone(), true), &state)).expect("点名");
            assert_eq!(picked_id(outcome), only);
        }
        assert_eq!(count_records(&fx), 3);
    }

    #[test]
    fn reset_only_clears_current_scope() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建 A 班");
        let class_b = run(class::create(&fx, "B 班", "#000000")).expect("建 B 班");
        seed_student(&fx, "2024001", "张三", class_a.id);
        seed_student(&fx, "2024002", "李四", class_b.id);
        let state = RollcallState::default();
        let scope_a = scope(vec![class_a.id]);
        let scope_b = scope(vec![class_b.id]);

        run(draw(&fx, &request(scope_a.clone(), false), &state)).expect("点 A 班");
        run(draw(&fx, &request(scope_b.clone(), false), &state)).expect("点 B 班");

        let b_before = run(draw(&fx, &request(scope_b.clone(), false), &state)).expect("B 班应已抽空");
        assert!(matches!(b_before, DrawOutcome::Exhausted { .. }));

        run(reset_called(&fx, &scope_a, &state)).expect("重置 A 班");
        let a_after = run(draw(&fx, &request(scope_a.clone(), false), &state)).expect("A 班应可再点");
        assert!(matches!(a_after, DrawOutcome::Picked { .. }));

        let b_after = run(draw(&fx, &request(scope_b.clone(), false), &state)).expect("B 班仍未重置");
        assert!(matches!(b_after, DrawOutcome::Exhausted { .. }), "{b_after:?}");
    }

    #[test]
    fn exhaustion_is_recomputed_from_current_roster() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建 A 班");
        let class_b = run(class::create(&fx, "B 班", "#000000")).expect("建 B 班");
        let first = seed_student(&fx, "2024001", "张三", class_a.id);
        let second = seed_student(&fx, "2024002", "李四", class_b.id);
        let tag_one = run(tag::create(&fx, "标签一", "#000000")).expect("建标签");
        let tag_two = run(tag::create(&fx, "标签二", "#000000")).expect("建标签");
        run(tag::apply(&fx, vec![first], vec![tag_one.id], Vec::new())).expect("打标签一");
        run(tag::apply(&fx, vec![second], vec![tag_two.id], Vec::new())).expect("打标签二");
        let state = RollcallState::default();

        // 同一个班级集合，只换标签：名册变了，未点学生也应重新计算
        let mut by_tag_one = scope(vec![class_a.id, class_b.id]);
        by_tag_one.tag_ids = vec![tag_one.id];
        assert_eq!(
            picked_id(run(draw(&fx, &request(by_tag_one.clone(), false), &state)).expect("点标签一")),
            first
        );
        assert!(matches!(
            run(draw(&fx, &request(by_tag_one, false), &state)).expect("标签一抽空"),
            DrawOutcome::Exhausted { total: 1 }
        ));

        let mut by_tag_two = scope(vec![class_a.id, class_b.id]);
        by_tag_two.tag_ids = vec![tag_two.id];
        assert_eq!(
            picked_id(run(draw(&fx, &request(by_tag_two.clone(), false), &state)).expect("点标签二")),
            second
        );
        assert!(matches!(
            run(draw(&fx, &request(by_tag_two, false), &state)).expect("标签二抽空"),
            DrawOutcome::Exhausted { total: 1 }
        ));

        // 两个人都已点过：更大的班级范围也应当直接抽空
        let all = scope(vec![class_a.id, class_b.id]);
        assert!(matches!(
            run(draw(&fx, &request(all, false), &state)).expect("全部抽空"),
            DrawOutcome::Exhausted { total: 2 }
        ));

        // 切回单班：该生已点过，仍然抽空，而不是被“总人数 1”误导
        let only_a = scope(vec![class_a.id]);
        assert!(matches!(
            run(draw(&fx, &request(only_a, false), &state)).expect("A 班抽空"),
            DrawOutcome::Exhausted { total: 1 }
        ));
    }

    #[test]
    fn empty_roster_and_invalid_scope_are_reported() {
        let fx = fixture::setup();
        let state = RollcallState::default();

        let empty = run(draw(&fx, &request(scope(vec![DEFAULT_CLASS_ID]), false), &state)).expect("空范围");
        assert!(matches!(empty, DrawOutcome::Empty));

        let err = run(roster(&fx, &scope(Vec::new()), &state)).expect_err("空班级列表应拒绝");
        assert!(err.to_string().contains("未选择班级"), "实际错误: {err}");
    }

    #[test]
    fn failed_insert_does_not_bump_counts() {
        let fx = fixture::setup();
        let class_a = run(class::create(&fx, "A 班", "#000000")).expect("建班");
        let first = seed_student(&fx, "2024001", "张三", class_a.id);
        let second = seed_student(&fx, "2024002", "李四", class_a.id);
        let state = RollcallState::default();
        let draw_scope = scope(vec![class_a.id]);

        let mut broken = request(draw_scope.clone(), false);
        broken.attendance_status = 999_999;
        run(draw(&fx, &broken, &state)).expect_err("不存在的出勤状态应被外键拒绝");
        assert_eq!(count_records(&fx), 0);
        assert_eq!(state.snapshot().len(), 0, "插入失败不应计数");

        let one = run(draw(&fx, &request(draw_scope.clone(), false), &state)).expect("点名");
        let two = run(draw(&fx, &request(draw_scope.clone(), false), &state)).expect("点名");
        let ids = [picked_id(one), picked_id(two)];
        assert!(ids.contains(&first) && ids.contains(&second), "失败不应吃掉候选: {ids:?}");
        let exhausted = run(draw(&fx, &request(draw_scope, false), &state)).expect("第三次");
        assert!(matches!(exhausted, DrawOutcome::Exhausted { total: 2 }));
    }
}
