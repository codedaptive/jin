use super::StoreCall;
use cjin_store::Deadline;
use std::sync::atomic::AtomicBool;

impl StoreCall {
    pub(crate) fn saying(say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            said: AtomicBool::new(false),
            absent: AtomicBool::new(false),
            timed_out: AtomicBool::new(false),
            say: Box::new(say),
        }
    }
}
