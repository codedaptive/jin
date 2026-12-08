//! `FailedBlock`: the error a `Failed Tests` section prints under its `FAIL` lines, while it is read.
//!
//! No sibling unit tests: it holds no logic. Its reading (`failed_block_read.rs`) is proved by
//! `read_tests_tests.rs` through `read_tests`.

/// The error under a run of `FAIL` lines in a `Failed Tests` section, read one line at a time: its first non-empty
/// line is each of those tests' message and its first `❯ <file>:<line>:<col>` line their place. It ends at the next
/// `⎯` divider or `FAIL` line. vitest prints several `FAIL` lines, one after another, over one error they share.
#[derive(Default)]
pub(super) struct FailedBlock {
    /// The entries of the `FAIL` lines the error is under, by their index in the entries read so far.
    pub(super) tests: Vec<usize>,
    /// Whether every line since the first of those `FAIL` lines is a `FAIL` line, so a next one shares the error.
    pub(super) joining: bool,
    /// Whether the error's first non-empty line has been read.
    pub(super) message_read: bool,
    /// Whether the error's first `❯ ` line has been read.
    pub(super) place_read: bool,
}
