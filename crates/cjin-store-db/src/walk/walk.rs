use super::tally::Tally;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Walk {
    pub(super) build_times: (String, String),
    pub(super) current: BTreeMap<String, i64>,
    pub(super) folders: BTreeSet<String>,
    pub(super) commits: BTreeSet<String>,
    pub(crate) tally: Tally,
}
