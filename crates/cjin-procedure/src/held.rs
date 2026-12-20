use cjin_store::Observation;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Held {
    pub read: HashMap<(String, String), Vec<Observation>>,
    pub missing: BTreeMap<String, String>,
}
