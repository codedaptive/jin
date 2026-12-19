use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use super::untracked::Untracked;

#[derive(Debug, Clone, Default)]
pub struct CargoBuild {
    pub binaries: BTreeMap<String, PathBuf>,
    pub workspace: PathBuf,
    pub target_dir: PathBuf,
    pub has_lib: bool,
    pub graph: Vec<Row>,
    pub unknown: Option<String>,
    pub untracked: Option<Untracked>,
    pub library_target: Option<String>,
    pub library: Vec<Row>,
    pub doctests: Option<Vec<String>>,
    pub normal: BTreeMap<String, BTreeSet<String>>,
}
