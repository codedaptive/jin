use std::collections::BTreeSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchedChanges {
    pub written: BTreeSet<String>,
    pub named: BTreeSet<String>,
    pub lost: bool,
    pub late: bool,
    pub mark_error: Option<String>,
}
