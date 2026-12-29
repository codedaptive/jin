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
    pub(crate) named: BTreeMap<String, BTreeSet<PathBuf>>,
    pub children: Vec<(u32, PathBuf)>,
    pub unseen: Vec<(u32, PathBuf)>,
}
