use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreError {
    pub path: PathBuf,
    pub detail: String,
}
