use super::Deadline;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl Deadline {
    pub fn spend(&self, since: Instant, now: Instant) {
        let nanos = u64::try_from(now.saturating_duration_since(since).as_nanos()).unwrap_or(u64::MAX);
        let _ = self.spent.try_update(Ordering::Relaxed, Ordering::Relaxed, |spent| {
            Some(spent.saturating_add(nanos))
        });
    }
}

#[cfg(test)]
#[path = "deadline_spend_tests.rs"]
mod tests;
