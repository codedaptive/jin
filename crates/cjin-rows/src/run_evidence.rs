use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Default, Clone, Debug, Eq, PartialEq)]
pub struct RunEvidence {
    pub created: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved: BTreeSet<PathBuf>,
}
