use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct Fake {
    pub versions: Option<Vec<(String, String)>>,
    pub ran: AtomicBool,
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
    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn tool_versions(&self, _runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if self.ran.load(Ordering::SeqCst) { self.versions.clone() } else { None }
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.ran.store(true, Ordering::SeqCst);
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
}
