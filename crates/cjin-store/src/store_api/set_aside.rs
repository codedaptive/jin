use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    pub old: PathBuf,
    pub new: PathBuf,
}
