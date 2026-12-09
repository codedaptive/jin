use std::fmt;

use ccvcslib::VcsError;

use super::ProofError;
use crate::entries::EntriesError;

/// Why a commit's check files could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitFilesError {
    /// The revision names no commit in the repository, as given.
    NoSuchCommit(String),
    /// git could not resolve the revision, list its tree or read a check file: ccvcslib's error, kept whole so a
    /// caller can tell git missing from git failing.
    Git(VcsError),
}

impl fmt::Display for CommitFilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommitFilesError::NoSuchCommit(rev) => write!(f, "no such commit: {rev}"),
            CommitFilesError::Git(error) => write!(f, "git failed: {error}"),
        }
    }
}

impl std::error::Error for CommitFilesError {}

/// The proof's error for the same failure: no such commit stays that, and a git error is `ProofError::Entries` with
/// git's words.
impl From<CommitFilesError> for ProofError {
    fn from(error: CommitFilesError) -> Self {
        match error {
            CommitFilesError::NoSuchCommit(rev) => ProofError::NoSuchCommit(rev),
            CommitFilesError::Git(error) => ProofError::Entries(EntriesError::from(error)),
        }
    }
}
