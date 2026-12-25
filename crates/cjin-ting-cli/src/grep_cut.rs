use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct GrepCut {
    pub failed: BTreeMap<String, BTreeSet<String>>,
    pub partial: bool,
}
