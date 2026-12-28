use crate::{RunError, TestRun};

impl RunError {
    pub fn with_kept(mut self, kept: Vec<Option<TestRun>>) -> Self {
        self.kept = kept;
        self
    }
}

#[cfg(test)]
#[path = "with_kept_tests.rs"]
mod tests;
