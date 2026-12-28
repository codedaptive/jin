#[cfg(test)]
#[path = "attempt_tests.rs"]
mod tests;

use super::FailedRoots;
use cjin_cases::TestCase;
use cjin_runner::{Ending, RunError, TestRun};

impl FailedRoots<'_> {
    pub(crate) fn attempt(
        &self, case: &TestCase, run: impl FnOnce() -> Result<Vec<TestRun>, RunError>,
    ) -> Result<Vec<TestRun>, RunError> {
        if self.contains(case) {
            return Err(RunError::from(Ending::NotStarted { message: format!("{}: launches ended", self.root(case)) }));
        }
        let outcome = run();
        if let Some(line) = outcome.as_ref().err().and_then(RunError::fatal_line) {
            self.note(case, &line);
        }
        outcome
    }
}
