use super::Database;
use cjin_store::Newest;
use std::collections::{HashMap, HashSet};

impl Database {
    pub(super) fn latest_keys_among(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        self.read("latest_keys", |store| {
            let names: HashSet<_> = tests.iter().map(String::as_str).collect();
            self.latest_keys_in(store, &names.into_iter().collect::<Vec<_>>())
        })
        .map_err(|e| self.failure("latest_keys", e))
    }
}
