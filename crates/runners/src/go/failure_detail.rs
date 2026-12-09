//! `FailureDetail`: the place and message of a failed go test, read from its lines one at a time.
//!
//! No logic of its own: `failure_detail_add.rs` reads a line and `failure_detail_found.rs` gives the answer, both
//! proved by `failure_detail_tests.rs`.

/// The place and message of a failed go test, from the lines it printed, fed one at a time (`add`) and read at
/// any point (`found`). It keeps only what the answer needs: the first place line and the first panic line seen,
/// never the lines themselves, so a reader holds one per test whatever the test printed.
#[derive(Debug, Default)]
pub(crate) struct FailureDetail {
    /// `(place, message)` of the first `<name>.go:<digits>: <message>` line.
    pub(super) place: Option<(String, String)>,
    /// The text after `panic: ` of the first line starting so.
    pub(super) panic: Option<String>,
}
