use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn no_store(&self) {
        self.no_store.store(true, Ordering::Relaxed);
    }
}
