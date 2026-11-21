//! `GoEvent`: one `go test -json` event.
//!
//! No sibling unit tests: it holds no logic. `parse_event_tests.rs` checks the events `parse_event` builds.

/// One event `go test -json` (test2json) prints on a line of its own: what happened, in which package and test,
/// and the text the event carries. Only the keys the go runner reads are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GoEvent {
    /// `Action`: `start`, `run`, `output`, `pass`, `fail`, `skip`, `build-output`, `build-fail`, and others.
    pub(crate) action: String,
    /// `Package`, absent from the build events, which carry `ImportPath` instead.
    pub(crate) package: Option<String>,
    /// `Test`, the test's name as go prints it (`TestX/case_1` for a subtest); absent from package events.
    pub(crate) test: Option<String>,
    /// `Output`, the text an `output` or `build-output` event carries, its newline included.
    pub(crate) output: Option<String>,
}
