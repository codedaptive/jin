use std::fmt;

use crate::entries::EntriesError;

/// Why the trusted keys could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignatureError {
    /// git could not read the key file at the trusted ref, a ref it cannot read included.
    Read(EntriesError),
    /// A line of `validation/tensile.pub` that is not a minisign public key: its 1-based number and why.
    KeyFile { line: usize, why: String },
}

impl fmt::Display for SignatureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignatureError::Read(error) => write!(f, "cannot read the trusted keys: {error}"),
            SignatureError::KeyFile { line, why } => {
                write!(f, "validation/tensile.pub line {line} is not a public key: {why}")
            }
        }
    }
}

impl std::error::Error for SignatureError {}
