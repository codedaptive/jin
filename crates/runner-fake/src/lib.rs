//! A runner with a known inventory and one result per case.
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Fake {
    pub listing_error: Option<ListingError>,
    pub ignored: Vec<String>,
    pub needs_features: Vec<String>,
    pub needs_features_folders: BTreeMap<String, String>,
    pub rows: Vec<Row>,
    pub results: BTreeMap<String, Result<TestRun, RunError>>,
    pub built_from: BTreeMap<(String, String), bool>,
}
impl Runner for Fake {
    fn list(&self, _runner: &RunnerConfig, _root: &str) -> Result<Discovery, ListingError> {
        if let Some(error) = &self.listing_error {
            return Err(error.clone());
        }
        Ok(Discovery {
            ignored: self.ignored.clone(), rows: self.rows.clone(), tests: self.results.keys().cloned().collect(),
            needs_features: self.needs_features.clone(), needs_features_folders: self.needs_features_folders.clone(),
        })
    }
    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let mut results = cases.iter().map(|case| {
            self.results.get(&case.id).cloned().unwrap_or_else(|| Err(RunError::gone(&case.id)))
        }).collect::<Result<Vec<_>, _>>()?;
        if results.len() > 1 {
            let mut rows: Vec<_> = results.iter().flat_map(|run| run.rows.iter().cloned()).collect();
            rows.sort();
            rows.dedup();
            for run in &mut results { run.rows.clone_from(&rows); }
        }
        Ok(results)
    }
    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.built_from.get(&(case.file(), file.to_owned())).copied()
    }
}
