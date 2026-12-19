use super::{CallKind, StoreCall};
use cjin_store::Deadline;
use std::sync::OnceLock;

impl StoreCall {
    pub(crate) fn saying(kind: CallKind, say: impl Fn(&str) + Send + Sync + 'static) -> StoreCall {
        Self {
            deadline: Deadline::new(Deadline::DEFAULT),
            kind,
            reason: OnceLock::new(),
            say: Box::new(say),
        }
    }
}
