use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ProcessReport {
    pub image: Option<PathBuf>,
    pub read_loss: Option<crate::UnseenWhy>,
    pub read: BTreeMap<PathBuf, crate::ReadKind>,
    pub unresolved: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved_removed: BTreeSet<PathBuf>,
    pub unresolved_rename_from: BTreeSet<PathBuf>,
    pub unresolved_rename_to: BTreeSet<PathBuf>,
    pub(crate) named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub children: Vec<(u32, PathBuf)>,
    pub unseen: Vec<(u32, PathBuf)>,
}
