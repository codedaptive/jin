use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn unusable(&self) -> bool {
        self.said.load(Ordering::SeqCst)
    }
}
