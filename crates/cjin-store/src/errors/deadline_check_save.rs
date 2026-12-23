use super::{Deadline, Unusable};
use std::time::Instant;

impl Deadline {
    pub fn check_save(&self, call: &str, since: Instant, now: Instant) -> Result<(), Unusable> {
        if now.saturating_duration_since(since) >= self.limit {
            return Err(Unusable::new(format!(
                "{call}: a save ran past its {} s bound",
                self.limit.as_secs()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "deadline_check_save_tests.rs"]
mod tests;
