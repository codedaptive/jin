use super::Evaluator;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::Mutex;

impl Evaluator {
    pub fn new(top: &Path) -> Evaluator {
        Evaluator { separate: BTreeSet::new(), private: None, top: plain_path::plain(top),
            real_top: top.canonicalize().map(|real| plain_path::plain(&real)).map_err(|e| e.to_string()), cache: Mutex::new(HashMap::new()),
            tracked: BTreeSet::new(), commit: None, visible: None, entries: Vec::new(), outside: Vec::new(),
            walks: Mutex::new(BTreeMap::new()), outside_files: Mutex::new(Vec::new()), outside_faults: Vec::new(),
            outside_roots: Default::default(), watch_aliases: Default::default(),
            left_out: BTreeSet::new(), ignored: BTreeSet::new(), real: super::real_paths::RealPaths::on_disk() }
    }
}

#[cfg(test)]
#[path = "evaluator_new_tests.rs"]
mod tests;
