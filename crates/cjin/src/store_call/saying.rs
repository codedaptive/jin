use super::{CallKind, StoreCall};
use cjin_store::Deadline;
use std::sync::{atomic::AtomicBool, OnceLock};

impl StoreCall {
    pub(crate) fn saying(kind: CallKind, say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            kind,
            reason: OnceLock::new(),
            no_store: AtomicBool::new(false),
            out_of_time: AtomicBool::new(false),
            say: Box::new(say),
        }
    }
}
