#[cfg(test)]
#[path = "note_tests.rs"]
mod tests;

use super::FailedRoots;
use cjin_cases::TestCase;
use cjin_runner::FatalReach;
use std::sync::PoisonError;

impl FailedRoots<'_> {
    pub(crate) fn note(&self, case: &TestCase, line: &str) {
        match FatalReach::of(line) {
            FatalReach::Root => {
                self.failed.lock().unwrap_or_else(PoisonError::into_inner).insert(self.root(case).into());
            }
            FatalReach::Runner => {
                self.runners.lock().unwrap_or_else(PoisonError::into_inner).insert(case.runner.clone());
            }
            FatalReach::EveryLaunch => {}
        }
    }
}
