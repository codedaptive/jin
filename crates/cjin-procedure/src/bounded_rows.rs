use cjin_report::CheckDeadline;
use cjin_rows::{Row, RowSource, UNCHECKED};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

pub const CHECK_BUDGET: Duration = Duration::from_secs(60);

pub struct BoundedRows<'a> {
    pub(super) rows: &'a (dyn RowSource + Sync),
    pub(super) clock: &'a (dyn Fn() -> Duration + Sync),
    budget: Duration,
    spent: AtomicU64,
    armed: AtomicBool,
    memo: Mutex<HashMap<Row, String>>,
    missed: Mutex<HashSet<Row>>,
    position: Mutex<(String, String)>,
    pub(super) fired: Mutex<Option<(String, String, f64, Duration)>>,
}

impl<'a> BoundedRows<'a> {
    pub fn new(
        rows: &'a (dyn RowSource + Sync),
        clock: &'a (dyn Fn() -> Duration + Sync),
        budget: Duration,
    ) -> Self {
        Self {
            rows,
            clock,
            budget,
            spent: AtomicU64::new(0),
            armed: AtomicBool::new(true),
            memo: Mutex::default(),
            missed: Mutex::default(),
            position: Mutex::default(),
            fired: Mutex::default(),
        }
    }

    pub(crate) fn elapsed(&self) -> Duration {
        (self.clock)()
    }

    pub fn disarm(&self) {
        self.armed.store(false, Relaxed);
    }

    pub fn at(&self, node: &str, level: &str) {
        *self.position.lock().unwrap_or_else(PoisonError::into_inner) = (node.into(), level.into());
    }

    pub(crate) fn checked(&self) -> usize {
        self.memo.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    pub(crate) fn unchecked(&self) -> usize {
        self.missed.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    pub fn deadline(&self) -> Option<CheckDeadline> {
        let (node, level, seconds_in, _) = self.fired.lock().unwrap_or_else(PoisonError::into_inner).clone()?;
        let rows_checked = self.checked();
        Some(CheckDeadline {
            rows_to_check: rows_checked + self.unchecked(),
            rows_checked,
            node,
            level,
            seconds_in,
        })
    }

    pub(super) fn check(&self, row: &Row, read: impl FnOnce() -> String) -> String {
        if cjin_discovery::in_look() {
            return read();
        }
        if !self.armed.load(Relaxed) {
            if self.missed.lock().unwrap_or_else(PoisonError::into_inner).contains(row) {
                return UNCHECKED.into();
            }
            return read();
        }
        let spent = Duration::from_nanos(self.spent.load(Relaxed));
        if spent >= self.budget {
            if let Some(answer) = self.memo.lock().unwrap_or_else(PoisonError::into_inner).get(row) {
                return answer.clone();
            }
            self.missed.lock().unwrap_or_else(PoisonError::into_inner).insert(row.clone());
            self.fired.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_with(|| {
                let (node, level) = self.position.lock().unwrap_or_else(PoisonError::into_inner).clone();
                (node, level, spent.as_secs_f64(), self.now())
            });
            return UNCHECKED.into();
        }
        let answer = self.timed(read);
        self.memo.lock().unwrap_or_else(PoisonError::into_inner).insert(row.clone(), answer.clone());
        answer
    }

    pub(super) fn timed<T>(&self, read: impl FnOnce() -> T) -> T {
        if !self.armed.load(Relaxed) {
            return read();
        }
        let start = (self.clock)();
        let answer = read();
        let elapsed = (self.clock)().saturating_sub(start);
        let nanos = u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX);
        self.spent.update(Relaxed, Relaxed, |spent| spent.saturating_add(nanos));
        answer
    }
}
