use super::MissingStore;
use cjin_store::{FileTime, Observations, Recorded, SavedRun, Store, StoredObservation, Unusable};
use std::collections::{BTreeSet, HashMap};

impl Observations for MissingStore<'_> {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Vec<Recorded>>, String> {
        Ok(self.read(|s| s.observations_of(tests)))
    }

    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        Ok(self.read(|s| s.unsettled_among(prefixes)))
    }

    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        read_record(self, |s| s.output_for(id))
    }

    fn observation_of(&self, id: &str) -> Result<Option<StoredObservation>, String> {
        read_record(self, |s| s.observation_of(id))
    }

    fn save_runs(&self, runs: &[SavedRun], files: &[FileTime<'_>]) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs(runs, files))
    }

    fn save_runs_made_with(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs_made_with(runs, runner, root, tools, files))
    }

    fn save_runs_replacing(
        &self, runs: &[SavedRun], runner: &str, root: &str, tools: &[(String, String)],
        replaced: &[(String, Vec<String>)], kept: &[String], files: &[FileTime<'_>],
    ) -> Result<Vec<String>, String> {
        self.write(vec![String::new(); runs.len()], |s| s.save_runs_replacing(runs, runner, root, tools, replaced, kept, files))
    }

    fn save_run(&self, run: &SavedRun, files: &[FileTime<'_>]) -> Result<String, String> {
        self.write(String::new(), |s| s.save_run(run, files))
    }

    fn clear_tests(&self, tests: &[String]) -> Result<usize, String> {
        self.write(0, |s| s.clear_tests(tests))
    }

    fn forget_test(&self, test: &str, keys: &[String], because: Option<&str>) -> Result<usize, String> {
        self.write(0, |s| s.forget_test(test, keys, because))
    }
}

pub(super) fn read_record<T>(store: &MissingStore<'_>, read: impl FnOnce(&(dyn Store + Sync)) -> Result<Option<T>, String>)
    -> Result<Option<T>, String> {
    if store.unusable() {
        return Ok(None);
    }
    store.call(read).or_else(|error| match Unusable::of(&error) {
        Some(problem) => {
            store.mark_unusable(problem, false);
            Ok(None)
        }
        None => Err(error),
    })
}
