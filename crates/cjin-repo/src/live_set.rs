use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveSet {
    pub folders: BTreeSet<PathBuf>,
    pub commits: BTreeSet<String>,
}
