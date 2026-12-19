use super::UnusableStore;
use cjin_rows::Row;
use cjin_store::{Paths, Unusable};
use std::collections::{BTreeSet, HashMap};

impl Paths for UnusableStore {
    fn groups_of(&self, _: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn tests_for_paths(&self, _: &str, _: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn readers(&self, _: &str, _: &str) -> Result<BTreeSet<(String, String)>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn built_from(&self, _: &str, _: &str, _: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
