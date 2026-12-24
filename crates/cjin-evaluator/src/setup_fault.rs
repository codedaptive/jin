use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetupFault {
    WorktreeUnresolved { folder: PathBuf, error: String },
}
