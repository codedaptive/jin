use std::fmt;

use crate::entries::EntriesError;
use crate::key::KeyError;
use crate::signature::SignatureError;

use super::PackageProblem;

/// Why the proof at a commit could not be given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofError {
    /// The revision names no commit in the repository, as given.
    NoSuchCommit(String),
    /// git could not list or read the commit.
    Entries(EntriesError),
    /// A check's key could not be made from its hashes.
    Key(KeyError),
    /// A check's package cover could not be resolved at the commit: the check's place and why.
    Package(PackageProblem),
    /// The trusted keys for a signed check could not be read: git failed, or a key file line is not a key.
    Signature(SignatureError),
}

impl fmt::Display for ProofError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProofError::NoSuchCommit(rev) => write!(f, "no such commit: {rev}"),
            ProofError::Entries(error) => write!(f, "cannot read the commit: {error}"),
            ProofError::Key(error) => write!(f, "cannot make a check's key: {error}"),
            ProofError::Package(why) => write!(f, "cannot resolve a check's package cover: {why}"),
            // A read error already says it could not read the trusted keys.
            ProofError::Signature(error @ SignatureError::Read(_)) => write!(f, "{error}"),
            ProofError::Signature(error) => write!(f, "cannot read the trusted keys: {error}"),
        }
    }
}

impl std::error::Error for ProofError {}

impl From<EntriesError> for ProofError {
    fn from(error: EntriesError) -> Self {
        ProofError::Entries(error)
    }
}

impl From<KeyError> for ProofError {
    fn from(error: KeyError) -> Self {
        ProofError::Key(error)
    }
}

impl From<SignatureError> for ProofError {
    fn from(error: SignatureError) -> Self {
        ProofError::Signature(error)
    }
}
