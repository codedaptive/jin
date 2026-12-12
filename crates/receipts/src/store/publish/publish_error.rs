use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishError {
    Io(String),
    ListMismatch { expected: String, got: String },
    LogChanged { path: PathBuf },
    NotSettled,
}
