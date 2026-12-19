use super::{Deadline, Unusable};
use std::time::Instant;

impl Deadline {
    pub fn check_save(&self, call: &str, since: Instant) -> Result<(), Unusable> {
        if since.elapsed() >= self.limit {
            return Err(Unusable::new(format!(
                "{call}: a save ran past its {} s bound; the tests it would have answered run fresh",
                self.limit.as_secs()
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "deadline_check_save_tests.rs"]
mod tests;
