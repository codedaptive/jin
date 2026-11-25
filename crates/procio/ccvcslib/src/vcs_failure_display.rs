//! `VcsFailure`'s `Display`: its message.

use super::VcsFailure;
use std::fmt;

/// Writes the message only; the exit status is for callers that read it, not part of the text.
impl fmt::Display for VcsFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
