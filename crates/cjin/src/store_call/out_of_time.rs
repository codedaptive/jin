use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn out_of_time(&self) -> bool {
        self.timed_out.load(Ordering::SeqCst)
    }
}
