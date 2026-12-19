use super::{CallKind, StoreCall};
use cjin_store::Deadline;
use std::sync::OnceLock;

impl StoreCall {
    pub(crate) fn saying(say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            kind: CallKind::RunsTests,
            reason: OnceLock::new(),
            say: Box::new(say),
        }
    }
}
