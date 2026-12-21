use crate::Note;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reach {
    pub tests: BTreeMap<String, Option<String>>,
    pub uncertain: BTreeSet<String>,
    pub complete: bool,
    pub notes: Vec<Note>,
    pub stale: Vec<String>,
}

impl Default for Reach {
    fn default() -> Self {
        Self { tests: BTreeMap::new(), uncertain: BTreeSet::new(), complete: true, notes: Vec::new(), stale: Vec::new() }
    }
}

mod not_ready;
mod not_ready_where;
mod remarks;
mod stops;
