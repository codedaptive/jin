use crate::{Observation, SavedRun, StoredObservation};
use std::collections::{BTreeSet, HashMap};

pub trait Observations {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String>;
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String>;
    fn output_for(&self, id: &str) -> Result<Option<String>, String>;
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String>;
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String>;
    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
    ) -> Result<Vec<String>, String>;
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String>;
    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String>;
    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String>;
}
