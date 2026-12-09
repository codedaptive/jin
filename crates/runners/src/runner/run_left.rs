//! `RunLeft`: what a run that exited left for its runner to read.
//!
//! No sibling unit tests: it holds no logic. It is proved by `run/exited_verdict_tests.rs`, which reads runs through
//! it.

use std::ffi::OsStr;
use std::io::BufRead;

use crate::text::RunLog;

/// What an exited run left: its exit code, its log to read line by line (`log`), the results file opened to be read
/// once from its start, or why it could not be opened (`None` when no file was opened), the check's `broken_when`
/// phrases, and the cargo home an ordinary run uses (`None` when none of `CARGO_HOME`, `HOME` and `USERPROFILE` is
/// set), which the cargo reader names in an offline run's reason.
pub(crate) struct RunLeft<'a> {
    pub(crate) code: i32,
    pub(crate) log: &'a RunLog<'a>,
    pub(crate) results: Option<Result<Box<dyn BufRead + 'a>, String>>,
    pub(crate) broken_when: &'a [String],
    pub(crate) cargo_home: Option<&'a OsStr>,
}
