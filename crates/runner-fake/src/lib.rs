//! A runner with a known inventory and one result per case.
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Fake {
    pub holders: BTreeMap<String, String>,
    pub listing_error: Option<ListingError>,
    pub ignored: Vec<String>,
    pub rows: Vec<Row>,
    pub results: BTreeMap<String, Result<TestRun, RunError>>,
}
impl Runner for Fake {
    fn holder_of(&self, case: &TestCase) -> Option<String> {
        self.holders.get(&case.id).cloned()
    }
    fn list(&self, _runner: &RunnerConfig, _root: &str) -> Result<Discovery, ListingError> {
        if let Some(error) = &self.listing_error {
            return Err(error.clone());
        }
        Ok(Discovery { ignored: self.ignored.clone(), rows: self.rows.clone(), tests: self.results.keys().cloned().collect() })
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let mut results = cases.iter().map(|case| {
            self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::unknown(&case.id)))
        }).collect::<Result<Vec<_>, _>>()?;
        if results.len() > 1 {
            let mut rows: Vec<_> = results.iter().flat_map(|run| run.rows.iter().cloned()).collect();
            rows.sort();
            rows.dedup();
            for run in &mut results { run.rows.clone_from(&rows); }
        }
        Ok(results)
    }
}
