use super::MissingStore;
use cjin_rows::Row;
use cjin_store::Paths;
use std::collections::{BTreeSet, HashMap};

impl Paths for MissingStore<'_> {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String> {
        Ok(self.read(|s| s.groups_of(wanted)))
    }

    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Ok(self.read(|s| s.tests_for_paths(name, hash)))
    }

    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String> {
        Ok(self.read(|s| s.readers(kind, name)))
    }

    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String> {
        Ok(self.read(|s| s.built_from(kind, name, hash)))
    }
}
