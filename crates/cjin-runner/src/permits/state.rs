use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct State {
    pub(crate) shut: Option<std::time::Instant>,
    pub(crate) halted: bool,
    pub(crate) first: Option<std::time::Instant>,
    pub(crate) durations: BTreeMap<String, i64>,
    pub(crate) head: BTreeSet<String>,
}
