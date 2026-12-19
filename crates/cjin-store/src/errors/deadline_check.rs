use super::{Deadline, Unusable};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

impl Deadline {
    pub fn check(&self, call: &str, since: Instant) -> Result<(), Unusable> {
        let spent = Duration::from_nanos(self.spent.load(Ordering::Relaxed));
        if spent.saturating_add(since.elapsed()) >= self.limit {
            return Err(Unusable::new(format!(
                "{call}: the store's reads passed their {} s budget; the tests it would have answered run fresh",
                self.limit.as_secs()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "deadline_check_tests.rs"]
mod tests;
