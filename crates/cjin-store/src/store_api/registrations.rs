use crate::{Newest, SharedRows};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Default)]
pub struct Registrations {
    pub by_test: HashMap<String, BTreeMap<String, SharedRows>>,
    pub latest_key: HashMap<String, Newest>,
    pub duration_ms: HashMap<String, Option<i64>>,
    pub unread: HashMap<String, Vec<(String, String)>>,
    pub unreadable_inputs: HashMap<String, BTreeSet<String>>,
    pub missing: HashMap<String, BTreeMap<String, String>>,
}
