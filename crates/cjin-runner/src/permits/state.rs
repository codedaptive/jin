use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct State {
    pub(crate) shut: Option<std::time::Instant>,
    pub(crate) halted: bool,
    pub(crate) first: Option<std::time::Instant>,
    pub(crate) durations: BTreeMap<String, i64>,
    pub(crate) file_durations: BTreeMap<String, i64>,
    pub(crate) files: BTreeMap<String, String>,
    pub(crate) head: BTreeSet<String>,
}
