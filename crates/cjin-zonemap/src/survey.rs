//! What one `cjin init` found.
use cjin_cases::ZoneConfig;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default)]
pub struct Survey {
    pub zones: Vec<ZoneConfig>,
    pub files: Vec<String>,
    pub used: BTreeMap<String, BTreeSet<String>>,
    pub uncertain: BTreeMap<String, BTreeSet<String>>,
    pub zone_tests: BTreeMap<String, String>,
    pub notes: Vec<String>,
    pub above: Vec<String>,
    pub done: Vec<String>,
    pub units: Vec<(String, Option<Vec<String>>)>,
    pub names: BTreeMap<String, String>,
    pub tests: BTreeSet<String>,
    pub test_units: BTreeSet<String>,
    pub above_tests: BTreeSet<String>,
    pub own: BTreeMap<String, usize>,
}

impl Survey {
    pub(crate) fn is_test(&self, file: &str) -> bool {
        self.tests.contains(file) || self.zone_tests.contains_key(file)
    }
}
