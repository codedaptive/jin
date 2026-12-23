use super::{Deadline, Unusable};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

impl Deadline {
    pub fn check(&self, call: &str, since: Instant, now: Instant) -> Result<(), Unusable> {
        let first = self.first.get_or_init(|| since);
        let window = *self.window.lock().unwrap_or_else(|e| e.into_inner());
        let (elapsed, limit) = match window {
            Some(total) => (now.saturating_duration_since(*first), total),
            None => {
                let spent = Duration::from_nanos(self.spent.load(Ordering::Relaxed));
                (spent.saturating_add(now.saturating_duration_since(since)), self.limit)
            }
        };
        if elapsed >= limit {
            return Err(Unusable::new(format!(
                "{call}: the store's reads passed their {} s budget",
                limit.as_secs()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "deadline_check_tests.rs"]
mod tests;
