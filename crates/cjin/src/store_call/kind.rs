use super::{CallKind, StoreCall};

impl StoreCall {
    pub(crate) fn kind(mut self, kind: CallKind) -> StoreCall {
        self.kind = kind;
        self
    }
}
