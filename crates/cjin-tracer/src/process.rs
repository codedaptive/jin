use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Default, Clone)]
pub struct Process {
    pub parent: u32,
    pub image: PathBuf,
    pub paths: BTreeMap<PathBuf, &'static str>,
    pub writes: BTreeSet<PathBuf>,
    pub unresolved: BTreeSet<PathBuf>,
    pub removed: BTreeSet<PathBuf>,
    pub renamed: BTreeMap<PathBuf, PathBuf>,
    pub unresolved_removed: BTreeSet<PathBuf>,
    pub unresolved_rename_from: BTreeSet<PathBuf>,
    pub unresolved_rename_to: BTreeSet<PathBuf>,
}
