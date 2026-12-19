use super::MissingStore;
use cjin_store::{Observations, Observed, SavedRun, Unusable};
use std::collections::{BTreeSet, HashMap};

impl Observations for MissingStore<'_> {
    fn observations_of(&self, tests: &[String]) -> Result<HashMap<(String, String), Observed>, String> {
        let observed = self.read(|s| s.observations_of(tests));
        if let Some(reason) = self.unusable_reason() {
            return Err(Unusable::new(reason).to_string());
        }
        if let Some(reason) = observed.values().filter_map(|entry| match entry {
            Observed::Missing(reason) => Some(reason),
            Observed::Read(_) => None,
        }).min() {
            self.note_unread(reason.clone());
        }
        Ok(observed)
    }

    fn unsettled_among(&self, prefixes: &[String]) -> Result<BTreeSet<String>, String> {
        Ok(self.read(|s| s.unsettled_among(prefixes)))
    }

    fn output_for(&self, id: &str) -> Result<Option<String>, String> {
        let mut damaged = None;
        let output = self.read(|s| match s.output_for(id) {
            Err(e) if Unusable::of(&e).is_none() => {
                damaged = Some(e);
                Ok(None)
            }
            read => read,
        });
        match damaged {
            Some(e) => {
                self.note_unread(e.clone());
                Err(e)
            }
            None => Ok(output),
        }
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
