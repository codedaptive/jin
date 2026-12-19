use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Default, Clone)]
pub(super) struct UnitsUntracked {
    pub(super) manifests: Vec<PathBuf>,
    pub(super) edges: Vec<BTreeSet<usize>>,
    pub(super) files: Vec<BTreeMap<String, String>>,
}
