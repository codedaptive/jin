//! A `VcsFailure` from words alone.

use super::VcsFailure;

/// The failure with `message` and no exit status: a failure that is not git exiting.
impl From<&str> for VcsFailure {
    fn from(message: &str) -> Self {
        VcsFailure { message: message.to_string(), exit_status: None }
    }
}
