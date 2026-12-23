use crate::{Observation, SavedRun, StoredObservation};
use std::collections::{BTreeSet, HashMap};

pub trait Observations {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String>;
    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String>;
    fn output_for(&self, id: &str) -> Result<Option<String>, String>;
    fn observation_of(&self, _id: &str) -> Result<Option<StoredObservation>, String> {
        Err("observation_of is not forwarded by this store".into())
    }
    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String>;
    fn save_runs_made_with(&self, runs: &[SavedRun], _runner: &str, _tools: &[(String, String)]) -> Result<Vec<String>, String> {
        self.save_runs(runs)
    }
    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.save_runs(std::slice::from_ref(run))?.pop().ok_or_else(|| "missing result id".into())
    }
    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String>;
    fn save_runs_replacing(
        &self, _runs: &[SavedRun], _replaced: &[(String, Vec<String>)], _kept: &[String],
    ) -> Result<Vec<String>, String> {
        Err("save_runs_replacing is not forwarded by this store".into())
    }
    fn forget_passes(&self, _tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        Err("forget_passes is not forwarded by this store".into())
    }
}
