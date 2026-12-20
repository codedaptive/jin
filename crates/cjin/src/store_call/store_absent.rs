use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn store_absent(&self) -> bool {
        self.no_store.load(Ordering::Relaxed)
    }
}
