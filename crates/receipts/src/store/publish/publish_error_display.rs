use std::fmt;

use super::PublishError;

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
