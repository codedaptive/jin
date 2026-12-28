use super::MissingStore;
use cjin_store::Recorded;
use std::collections::HashMap;

impl MissingStore<'_> {
    pub fn observations_checked(&self, tests: &[String]) -> Option<HashMap<(String, String), Vec<Recorded>>> {
        self.read(|store| store.observations_of(tests).map(Some))
    }
}
