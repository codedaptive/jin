use std::fmt;
use std::io;
use std::path::PathBuf;

/// Why a receipt was not published.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PublishError {
    /// A file could not be written or removed.
    Io(String),
    /// The test names given do not hash to the list the receipt names: `expected` is the receipt's, `got` the
    /// names' hash.
    ListMismatch { expected: String, got: String },
    /// The copy kept from the log is not the log the receipt was sealed with (its character count or hash differs),
    /// as when the log changed after its `LogPart` was taken; `path` is the log given.
    LogChanged { path: PathBuf },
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
        }
    }
}

impl std::error::Error for PublishError {}

impl From<io::Error> for PublishError {
    fn from(error: io::Error) -> Self {
        PublishError::Io(error.to_string())
    }
}
