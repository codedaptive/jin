use super::Deadline;
use std::time::Duration;

impl Deadline {
    pub fn limit(&self) -> Duration {
        self.limit
    }
}

#[cfg(test)]
#[path = "deadline_limit_tests.rs"]
mod tests;
