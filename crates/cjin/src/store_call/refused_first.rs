use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn refused_first(&self) -> bool {
        self.refused_first.load(Ordering::SeqCst)
    }
}
