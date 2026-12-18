use crate::Database;
use cjin_store::Deadline;

impl Database {
    pub fn with_deadline(mut self, deadline: Deadline) -> Database {
        self.2 = deadline;
        self
    }

    #[allow(dead_code)]
    pub(super) fn deadline(&self) -> &Deadline {
        &self.2
    }
}

#[cfg(test)]
#[path = "with_deadline_tests.rs"]
mod tests;
