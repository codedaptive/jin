use super::StoreCall;
use cjin_store::Unusable;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        if self.said.swap(true, Ordering::SeqCst) {
            return;
        }
        crate::fault_log::log_fault("ccjin", "store-unusable");
        let reason = Unusable::of(why).map_or_else(|| why.strip_prefix("4:").unwrap_or(why).to_owned(), |e| e.reason);
        (self.say)(&format!(
            "Jin cannot use its store for this call ({reason}): what it would answer runs fresh, and this call saves nothing to it."
        ));
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
