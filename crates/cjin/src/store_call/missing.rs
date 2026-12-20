use super::StoreCall;
use cjin_store::Unusable;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl StoreCall {
    pub(crate) fn missing(&self, why: &str) {
        let unusable = Unusable::of(why);
        let reason = unusable.as_ref().map_or_else(|| why.strip_prefix("4:").unwrap_or(why), |e| e.reason.as_str());
        if self.reason.set(reason.to_owned()).is_err() {
            return;
        }
        if unusable.is_some() {
            let expired = reason.split_once(": ").is_some_and(|(name, _)| {
                self.deadline.check(name, Instant::now()).err().is_some_and(|d| d.reason == reason)
            });
            self.out_of_time.store(expired, Ordering::Relaxed);
        }
        (self.say)(&format!(
            "Jin cannot use its store for this call ({reason}): {}, and this call saves nothing to it.",
            self.kind.meaning()
        ));
    }
}

#[cfg(test)]
#[path = "missing_tests.rs"]
mod tests;
