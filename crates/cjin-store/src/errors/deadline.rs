use super::Unusable;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

mod check_save;

#[derive(Debug, Clone)]
pub struct Deadline {
    limit: Duration,
    spent: Arc<AtomicU64>,
}

impl Deadline {
    pub const DEFAULT: Duration = Duration::from_secs(60);

    pub fn new(limit: Duration) -> Deadline {
        Deadline { limit, spent: Arc::new(AtomicU64::new(0)) }
    }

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

    pub fn spend(&self, since: Instant) {
        let nanos = u64::try_from(since.elapsed().as_nanos()).unwrap_or(u64::MAX);
        let _ = self.spent.try_update(Ordering::Relaxed, Ordering::Relaxed, |spent| {
            Some(spent.saturating_add(nanos))
        });
    }
}

#[cfg(test)]
#[path = "deadline_tests.rs"]
mod tests;
