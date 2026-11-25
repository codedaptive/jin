//! A `VcsFailure` from an owned message alone.

use super::VcsFailure;

/// The failure with `message` and no exit status: a failure that is not git exiting.
impl From<String> for VcsFailure {
    fn from(message: String) -> Self {
        VcsFailure { message, exit_status: None }
    }
}
