//! `RunLeft`: what a run that exited left for its runner to read.
//!
//! No sibling unit tests: it holds no logic. It is proved by `run/exited_verdict_tests.rs`, which reads runs through it.

/// What an exited run left: its exit code, its logged output, the results file's text or why it could not be read
/// (`None` when no file was read), and the check's `broken_when` phrases.
pub(crate) struct RunLeft<'a> {
    pub(crate) code: i32,
    pub(crate) output: &'a str,
    pub(crate) results: Option<Result<String, String>>,
    pub(crate) broken_when: &'a [String],
}
