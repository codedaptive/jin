use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CannotWatch {
    pub folder: PathBuf,
    pub cause: String,
}
