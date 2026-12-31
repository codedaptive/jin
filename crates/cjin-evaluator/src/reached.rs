use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Reached {
    pub(super) name: PathBuf,
    pub(super) links: usize,
    pub(super) key: PathBuf,
}
