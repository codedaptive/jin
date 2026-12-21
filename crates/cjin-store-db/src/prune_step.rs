use super::tally::Tally;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Walk {
    pub(super) current: BTreeMap<String, i64>,
    pub(super) folders: BTreeSet<String>,
    pub(super) commits: BTreeSet<String>,
    pub(super) tally: Tally,
}
