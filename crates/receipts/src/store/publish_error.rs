use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishError {
    Io(String),
    ListMismatch { expected: String, got: String },
    LogChanged { path: PathBuf },
    NotSettled,
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PublishError::Io(error) => write!(f, "cannot write the receipt: {error}"),
            PublishError::ListMismatch { expected, got } => {
                write!(f, "the receipt names the test list {expected}, but the names given hash to {got}")
            }
            PublishError::LogChanged { path } => write!(
                f,
                "the log {} changed while it was kept: its length or hash is not the one the receipt was sealed with",
                path.display()
            ),
            PublishError::NotSettled => {
                write!(f, "the top jin.toml has a problem, so where receipts are kept is not settled: nothing is written")
            }
        }
    }
}

impl std::error::Error for PublishError {}

impl From<io::Error> for PublishError {
    fn from(error: io::Error) -> Self {
        PublishError::Io(error.to_string())
    }
}
