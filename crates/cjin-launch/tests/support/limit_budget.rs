use cjin_runner::Budget;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;

pub struct LimitBudget(pub AtomicUsize);

impl Budget for LimitBudget {
    fn fits(&self, _: Duration) -> bool { self.0.load(SeqCst) > 0 }
    fn spend(&self) { self.0.fetch_sub(1, SeqCst); }
}
