//! `PendingFailure`: a failed test of a plain `go test` transcript whose detail may still come.
//!
//! No logic of its own: its reading is `pending_failure_read.rs`, proved through `plain_entries` by
//! `plain_entries_tests.rs`.

use super::failure_detail::FailureDetail;

/// A `--- FAIL:` line's entry while the lines after it are read (`plain_entries`): its detail can be in the lines
/// indented deeper than it, which come after it, so the entry waits until a line that is not deeper ends them.
pub(super) struct PendingFailure {
    /// The entry's index among the entries read so far.
    pub(super) at: usize,
    /// The indent of its `--- FAIL:` line.
    pub(super) depth: usize,
    /// The detail of the lines after it indented deeper than it, read so far.
    pub(super) deeper: FailureDetail,
    /// The detail of the lines between the last `=== RUN|NAME|CONT` line for its name and its `--- FAIL:` line.
    pub(super) before: FailureDetail,
    /// Whether a line after it has been read.
    pub(super) started: bool,
}
