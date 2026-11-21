use std::fmt;

/// Why a commit's covered entries could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntriesError {
    /// git could not be run, or exited with an error: what was asked and what it said.
    Git(String),
    /// git exited 0 but printed something that cannot be read: what was expected.
    BadOutput(String),
    /// A path that is not UTF-8, written lossily. Entries are keyed by UTF-8 paths, so the read fails with this.
    NotUtf8Path(String),
}

impl fmt::Display for EntriesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntriesError::Git(message) => write!(f, "git failed: {message}"),
            EntriesError::BadOutput(message) => write!(f, "unexpected git output: {message}"),
            EntriesError::NotUtf8Path(path) => write!(f, "path is not UTF-8: {path}"),
        }
    }
}

impl std::error::Error for EntriesError {}
