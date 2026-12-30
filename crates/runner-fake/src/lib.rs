use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use cjin_cases::{RunnerConfig, TestCase};
use cjin_rows::Row;
use cjin_runner::{Chain, Discovery, ListingError, RunError, Runner, TestRun};
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Fake {
    pub listing_error: Option<ListingError>,
    pub ignored: Vec<String>,
    pub rows: Vec<Row>,
    pub results: BTreeMap<String, Result<TestRun, RunError>>,
    pub versions: Option<Vec<(String, String)>>,
    pub ran: AtomicBool,
    pub bound_faults: cjin_runner::BoundFaults,
    pub permit: Option<std::sync::Arc<dyn cjin_runner::Permit>>,
}
impl Runner for Fake {
    fn tool_versions(&self, _runner: &RunnerConfig, _root: &Path) -> Option<Vec<(String, String)>> {
        if self.ran.load(Ordering::Relaxed) { self.versions.clone() } else { None }
    }
    fn list(&self, _runner: &RunnerConfig, _root: &str) -> Result<Discovery, ListingError> {
        if let Some(error) = &self.listing_error {
            return Err(error.clone());
        }
        Ok(Discovery { ignored: self.ignored.clone(), rows: self.rows.clone(), tests: self.results.keys().cloned().collect(), uncollected: Vec::new(), roles: Default::default(), evidence: Default::default() })
    }
    fn stored_file_of(&self, _case: &TestCase) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let Some(permit) = &self.permit else {
            return Err(RunError::from(cjin_runner::Ending::Fatal("runner-fake was given no permit, so it starts nothing".into())));
        };
        permit.start(cases)?;
        permit.started();
        self.ran.store(true, Ordering::Relaxed);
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
    fn chain(&self, _case: &TestCase) -> Chain {
        Chain::NoChain
    }
    fn faults_left(&self) -> Vec<cjin_runner::MetFault> {
        cjin_runner::BoundFaults::drain_together(&[&self.bound_faults])
    }
}
