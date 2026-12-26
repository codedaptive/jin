use crate::context::FailedRoots;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunError, RunFault, Runner, TestRun, Uncollected};
use std::path::Path;

pub(crate) struct FailedFirst<R> {
    inner: R,
    failed: FailedRoots,
}

impl<R> FailedFirst<R> {
    pub(crate) fn new(inner: R, failed: FailedRoots) -> Self {
        Self { inner, failed }
    }

    pub(crate) fn inner(&self) -> &R {
        &self.inner
    }

    pub(crate) fn map(self, change: impl FnOnce(R) -> R) -> Self {
        Self { inner: change(self.inner), failed: self.failed }
    }

    pub(crate) fn has_failed(&self, root: &str) -> bool {
        self.failed.keys().any(|(_, failed)| failed == root)
    }

    fn listed<T>(
        &self, runner: &RunnerConfig, root: &str, list: impl FnOnce(&R) -> Result<T, ListingError>,
    ) -> Result<T, ListingError> {
        match self.failed.get(&(runner.name.clone(), root.to_string())) {
            Some(text) => Err(ListingError::Fatal(text.clone())),
            None => list(&self.inner),
        }
    }
}

impl<R: Runner> Runner for FailedFirst<R> {
    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.inner.tool_versions(runner, root)
    }
    fn root_of(&self, runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        self.inner.root_of(runner, case)
    }
    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> {
        self.inner.ting_not_ready()
    }
    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.listed(runner, root, |inner| inner.list(runner, root))
    }
    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
        self.listed(runner, root, |inner| inner.list_collected(runner, root))
    }
    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        self.inner.run(case)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.inner.run_file(cases)
    }
    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.stored_file_of(case)
    }
    fn kept_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.inner.kept_file_of(case)
    }
    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        self.inner.file_of(case)
    }
    fn is_test_module(&self, file: &str) -> bool {
        self.inner.is_test_module(file)
    }
    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.inner.builds_from(case, file)
    }
    fn chain(&self, case: &TestCase) -> Chain {
        self.inner.chain(case)
    }
    fn may_hold(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.inner.may_hold(case, file)
    }
    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.inner.holder_of(case)
    }
    fn faults_left(&self) -> Vec<MetFault> {
        self.inner.faults_left()
    }
}
