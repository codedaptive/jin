use crate::{Chain, Discovery, ListingError, RunError, TestRun, Uncollected};
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use std::path::Path;

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;

pub trait Runner {
    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>>;
    fn root_of(&self, _runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        match &case.kind {
            TestKind::Cargo { root, .. } => Some(crate::root_key(root)),
            _ => None,
        }
    }
    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> { None }
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError>;
    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        Ok((self.list(runner, root)?, Vec::new()))
    }
    fn list_naming_unreadable(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        Ok((self.list(runner, root)?, Vec::new()))
    }
    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        let mut runs = self.run_file(&[case])?;
        if runs.len() != 1 { return Err(RunError::unknown(&case.id)); }
        Ok(runs.remove(0))
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError>;
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String>;
    fn kept_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.stored_file_of(case)
    }
    fn file_of(&self, case: &TestCase) -> Result<String, crate::RunFault> {
        Ok(case.file())
    }
    fn is_test_module(&self, file: &str) -> bool {
        cjin_cases::is_test_module_file(file)
    }
    fn builds_from(&self, _case: &TestCase, _file: &str) -> Option<bool> {
        None
    }
    fn chain(&self, case: &TestCase) -> Chain;
    fn may_hold(&self, _case: &TestCase, _file: &str) -> Option<bool> {
        None
    }
    fn holder_of(&self, _case: &TestCase) -> Option<String> {
        None
    }
    fn faults_left(&self) -> Vec<crate::MetFault> {
        Vec::new()
    }
}
