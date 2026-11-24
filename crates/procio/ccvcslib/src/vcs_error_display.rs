//! `VcsError`'s `Display`: one line per error.

use super::VcsError;
use std::fmt;

impl fmt::Display for VcsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VcsError::NotAWorkingCopy => f.write_str("not a working copy"),
            VcsError::Unavailable => f.write_str("version control unavailable"),
            VcsError::Failed(message) => f.write_str(message),
        }
    }
}
