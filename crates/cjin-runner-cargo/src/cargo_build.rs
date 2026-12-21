use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct CargoBuild {
    pub binaries: BTreeMap<String, PathBuf>,
    pub targets: Option<BTreeSet<String>>,
    pub workspace: PathBuf,
    pub target_dir: PathBuf,
    pub has_lib: bool,
    pub graph: Vec<Row>,
    pub unknown: Option<String>,
    pub untracked: BTreeSet<String>,
    pub library_target: Option<String>,
    pub library: Vec<Row>,
    pub normal: BTreeMap<String, BTreeSet<String>>,
    pub off: BTreeSet<String>,
    pub needs_features: Vec<String>,
    pub needs_features_folders: BTreeMap<String, String>,
}
