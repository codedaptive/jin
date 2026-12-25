use super::MissingStore;
use cjin_store::{Observation, Observations, SavedRun, StoredObservation, Unusable};
use std::collections::{BTreeSet, HashMap};

impl Observations for MissingStore<'_> {
    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        Ok(self.read(|s| s.observation_of(id)))
    }

    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        Ok(self.read(|s| s.observations_of(tests)))
    }

    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        Ok(self.read(|s| s.unsettled_among(prefixes)))
    }

    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        let mut unread = None;
        let output = self.read(|s| s.output_for(id).inspect_err(|e| {
            if Unusable::of(e).is_none() {
                unread = Some(e.clone());
            }
        }));
        unread.map_or(Ok(output), Err)
    }

    fn save_runs(&self, runs: &[SavedRun]) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs(runs))
    }

    fn save_runs_made_with(&self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)]) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs_made_with(runs, runner, root, tools))
    }

    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String],
    ) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs_replacing(runs, runner, root, tools, replaced, kept))
    }

    fn save_run(&self, run: &SavedRun) -> Result<String, String> {
        self.write(String::new(), |s| s.save_run(run))
    }

    fn forget_passes(&self, tests: &[(String, Vec<String>)]) -> Result<usize, String> {
        self.write(0, |s| s.forget_passes(tests))
    }

    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.write(0, |s| s.forget_test(test, keys, because))
    }
}
