//! A runner with a known inventory and one result per case.
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
/// Cases in a single source, indexed by their stable identifiers.
#[derive(Default)]
pub struct Fake {
    pub listing_error: Option<ListingError>,
    pub ignored: Vec<String>,
    pub rows: Vec<Row>,
    pub results: BTreeMap<String, Result<TestRun, RunError>>,
}
impl Runner for Fake {
    fn list(&self, _runner: &RunnerConfig, _root: &str) -> Result<Discovery, ListingError> {
        if let Some(error) = &self.listing_error {
            return Err(error.clone());
        }
        Ok(Discovery { ignored: self.ignored.clone(), rows: self.rows.clone(), tests: self.results.keys().cloned().collect() })
    }
    fn run(&self, case: &TestCase) -> Result<TestRun, RunError> {
        self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::unknown(&case.id)))
    }
}
