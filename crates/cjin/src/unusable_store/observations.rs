use super::UnusableStore;
use cjin_store::{Observation, Observations, SavedRun, StoredObservation, Unusable};
use std::collections::{BTreeSet, HashMap};

impl Observations for UnusableStore {
    fn observations_of(&self, _: &[String]) -> Result<HashMap<(String, String), Vec<Observation>>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn unsettled_among(&self, _: &[String]) -> Result<BTreeSet<String>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn output_for(&self, _: &str) -> Result<Option<String>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn observation_of(&self, _: &str) -> Result<Option<StoredObservation>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_runs(&self, _: &[SavedRun]) -> Result<Vec<String>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn forget_test(&self, _: &str, _: &[String]) -> Result<usize, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn save_runs_replacing(&self, _: &[SavedRun], _: &[(String, Vec<String>)], _: &[String]) -> Result<Vec<String>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn forget_passes(&self, _: &[(String, Vec<String>)]) -> Result<usize, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
