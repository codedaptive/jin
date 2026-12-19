use super::{CallKind, StoreCall};

impl StoreCall {
    pub(crate) fn new(kind: CallKind) -> StoreCall {
        Self::saying(kind, |line| eprintln!("cjin: {line}"))
    }
}
