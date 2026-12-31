#[cfg(test)]
#[path = "contains_tests.rs"]
mod tests;

use super::FailedRoots;
use cjin_cases::TestCase;
use std::sync::PoisonError;

impl FailedRoots<'_> {
    pub(crate) fn contains(&self, case: &TestCase) -> bool {
        self.failed.lock().unwrap_or_else(PoisonError::into_inner).contains(self.root(case))
            || self.runners.lock().unwrap_or_else(PoisonError::into_inner).contains(&case.runner)
    }
}
