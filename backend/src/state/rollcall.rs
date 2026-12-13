//! 点名进程内状态

use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct RollcallState {
    /// 学生 id -> 本次启动内被点次数；用计数而不是集合，便于以后做权重
    called: Mutex<HashMap<i64, u32>>,
    /// 同一时刻只允许一个 draw 在「选人 → 落库 → 计数」之间执行
    busy: AtomicBool,
}

impl RollcallState {
    /// 计数快照；调用方在锁外做候选过滤
    pub fn snapshot(&self) -> HashMap<i64, u32> {
        self.called.lock().clone()
    }

    /// 落库成功后计数 +1
    pub fn bump(&self, student_id: i64) {
        *self.called.lock().entry(student_id).or_insert(0) += 1;
    }

    /// 只清当前范围的学生，返回实际移除的人数
    pub fn reset(&self, ids: &HashSet<i64>) -> usize {
        let mut called = self.called.lock();
        let before = called.len();
        called.retain(|id, _| !ids.contains(id));
        before - called.len()
    }

    /// 占住 draw；已有 draw 在执行时返回 `None`
    pub fn try_begin(&self) -> Option<DrawGuard<'_>> {
        if self.busy.swap(true, Ordering::AcqRel) {
            return None;
        }
        Some(DrawGuard { busy: &self.busy })
    }
}

/// draw 的 RAII 占位：函数退出（含出错）自动释放
pub struct DrawGuard<'a> {
    busy: &'a AtomicBool,
}

impl Drop for DrawGuard<'_> {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::Release);
    }
}
