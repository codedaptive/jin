use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct GrepCut {
    pub failed: BTreeSet<String>,
    pub partial: bool,
}
