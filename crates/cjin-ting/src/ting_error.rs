use std::fmt;
use std::path::PathBuf;

/// Why Ting could not answer a query.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TingError {
    /// The configured program was not found.
    NotFound,
    /// The repository at this path has no index.
    NoIndex(PathBuf),
    /// This version lacks the tests command.
    TooOld(String),
    /// Another failure and its diagnostic.
    Other(String),
}

impl fmt::Display for TingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("Ting not found. Put ccting on PATH or set CJIN_CCTING to its path."),
            Self::NoIndex(top) => write!(f, "Ting has no index of {0}. Run ccting init {0}.", top.display()),
            Self::TooOld(v) => write!(f, "Ting {v} cannot list test files and levels; ccting tests needs Ting 1.0.1 or later. Install Ting 1.0.1 or later, or set CJIN_CCTING to its path."),
            Self::Other(message) => write!(f, "Ting failed: {message}"),
        }
    }
}

impl std::error::Error for TingError {}
