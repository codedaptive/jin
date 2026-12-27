use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Clone)]
pub(crate) struct Selection {
    pub all: Option<String>,
    pub files: BTreeMap<String, Vec<String>>,
    pub uncertain: BTreeMap<String, Vec<String>>,
    pub ignored: BTreeSet<String>,
    pub failure_holds: BTreeMap<String, bool>,
    pub ids: BTreeMap<String, Vec<String>>,
    pub absent: BTreeMap<String, (String, Vec<String>)>,
}

impl Selection {
    pub(crate) fn add(map: &mut BTreeMap<String, Vec<String>>, key: &str, why: String) {
        let reasons = map.entry(key.to_string()).or_default();
        if !reasons.contains(&why) {
            reasons.push(why);
        }
    }
}
