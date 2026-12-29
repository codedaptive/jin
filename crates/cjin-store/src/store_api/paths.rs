use cjin_rows::Row;
use std::collections::{BTreeSet, HashMap};

pub trait Paths {
    fn groups_of(&self, wanted: &[(String, String)]) -> Result<HashMap<(String, String), Vec<Row>>, String>;
    fn tests_for_paths(&self, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
    fn readers(&self, kind: &str, name: &str) -> Result<BTreeSet<(String, String)>, String>;
    fn built_from(&self, kind: &str, name: &str, hash: Option<&str>) -> Result<BTreeSet<(String, String)>, String>;
}
