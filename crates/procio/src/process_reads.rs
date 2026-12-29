use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ProcessReads {
    pub named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub parent: u32,
    pub image: PathBuf,
    pub paths: BTreeMap<PathBuf, crate::ReadKind>,
    pub unresolved: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved_removed: BTreeSet<PathBuf>,
    pub unresolved_rename_from: BTreeSet<PathBuf>,
    pub unresolved_rename_to: BTreeSet<PathBuf>,
}
