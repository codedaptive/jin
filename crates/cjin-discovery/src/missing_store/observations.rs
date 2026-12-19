use super::MissingStore;
use cjin_store::{Observation, Observations, SavedRun};
use std::collections::{BTreeSet, HashMap};

impl Observations for MissingStore<'_> {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        Ok(self.read(|s| s.observations_of(tests)))
    }

    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        Ok(self.read(|s| s.unsettled_among(prefixes)))
    }

    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        self.try_read(|s| s.output_for(id))
    }

    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs(runs))
    }

    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.write(String::new(), |s| s.save_run(run))
    }

    fn forget_test(&self, test: &str, keys: &[String]) -> Result<usize, String> {
        self.write(0, |s| s.forget_test(test, keys))
    }
}
