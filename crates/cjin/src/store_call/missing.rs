use super::StoreCall;
use std::sync::atomic::Ordering;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        let mut stored = self.reason.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if self.said.swap(true, Ordering::SeqCst) {
            return;
        }
        let reason = crate::unusable_reason::unusable_reason(why);
        *stored = Some(reason.clone());
        drop(stored);
        (self.say)(&format!("Jin cannot use its store for this call ({reason}); this call saves nothing to it."));
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
