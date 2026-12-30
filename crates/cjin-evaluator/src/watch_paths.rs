use std::collections::BTreeSet;
use std::path::PathBuf;

pub(super) struct WatchPaths<'a> {
    pub(super) roots: &'a [PathBuf],
    pub(super) tracked: Option<&'a BTreeSet<String>>,
}
