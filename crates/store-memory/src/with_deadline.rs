use crate::Memory;
use cjin_store::Deadline;

impl Memory {
    pub fn with_deadline(mut self, deadline: Deadline) -> Memory {
        self.1 = deadline;
        self
    }

    #[allow(dead_code)]
    pub(crate) fn deadline(&self) -> &Deadline {
        &self.1
    }
}

#[cfg(test)]
#[path = "with_deadline_tests.rs"]
mod tests;
