use std::fmt;

use ccvcslib::VcsError;

/// Why a commit's covered entries could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntriesError {
    /// git could not be run or exited with an error, or ccvcslib refused the question (a name where an object id is
    /// asked for) or could not read git's reply, a tracked path that is not UTF-8 included: what it said.
    Git(String),
    /// A file or link entry whose blob was not read, or a folder entry, which has no content: which entry.
    BadOutput(String),
    /// A link's target that is not UTF-8, written lossily. Entries are keyed by UTF-8 text, so the read fails with
    /// this.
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

/// A ccvcslib question that got no answer is `Git`, with the question's own words.
impl From<VcsError> for EntriesError {
    fn from(error: VcsError) -> Self {
        EntriesError::Git(error.to_string())
    }
}
