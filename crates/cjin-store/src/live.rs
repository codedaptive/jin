use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    pub folders: Vec<PathBuf>,
    pub commits: Vec<String>,
}
