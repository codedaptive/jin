use super::StoreCall;
use cjin_store::Unusable;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        if self.said.swap(true, Ordering::SeqCst) {
            return;
        }
        let unusable = Unusable::of(why);
        if let Some(error) = &unusable {
            let timed_out = error.reason.split_once(": ").is_some_and(|(name, _)| {
                self.deadline.check(name, Instant::now()).err().is_some_and(|d| d.reason == error.reason)
            });
            self.timed_out.store(timed_out, Ordering::SeqCst);
        }
        let reason = unusable.map_or_else(|| why.strip_prefix("4:").unwrap_or(why).to_owned(), |e| e.reason);
        (self.say)(&format!(
            "Jin cannot use its store for this call ({reason}): what it would answer runs fresh, and this call saves nothing to it."
        ));
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
