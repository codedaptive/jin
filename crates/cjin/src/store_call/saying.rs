use super::StoreCall;
use cjin_store::Deadline;
use std::sync::atomic::AtomicBool;

impl StoreCall {
    pub(crate) fn saying(say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            refused: std::sync::Mutex::new(None),
            refused_at: std::sync::Mutex::new(None),
            refused_first: AtomicBool::new(false),
            reason: std::sync::Mutex::new(None),
            said: AtomicBool::new(false),
            reporting: false,
            set_aside: std::sync::Mutex::new(None),
            named: Default::default(),
            say: Box::new(say),
        }
    }
}
