//! `FailureDetail::found`: the place and message read so far.
//!
//! No sibling unit tests: proved by `failure_detail_tests.rs`.

use super::failure_detail::FailureDetail;

impl FailureDetail {
    /// The place and message of the lines added so far: the first place line's place and message; else no place
    /// and the first panic line's text after `panic: `; else neither.
    pub(crate) fn found(&self) -> (Option<String>, Option<String>) {
        match &self.place {
            Some((place, message)) => (Some(place.clone()), Some(message.clone())),
            None => (None, self.panic.clone()),
        }
    }
}
