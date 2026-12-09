//! `build_time_from_log`: what a check's run log, in its file, shows of its build time (spec s7 and s11).
//!
//! No sibling unit tests: it reads a real file, which a unit test may not. Its rule is `build_time_from`'s, proved by
//! `build_time_tests.rs`; reading the file is `RunLog::file`'s, proved by `tests/run_check/build_time_from_log.rs`.

use std::path::Path;

use checks::Check;
use receipts::TimeAnswer;

use super::build_time_from::build_time_from;
use crate::text::RunLog;

/// The build seconds the check's runner reads from the run's log in the file at `log` (stdout and stderr in one
/// file), read line by line so the log is never held whole: `build_time_from`'s answer for that log, and
/// `NotObserved` for a log that cannot be read.
pub fn build_time_from_log(check: &Check, log: &Path) -> TimeAnswer {
    build_time_from(check, &RunLog::file(log))
}
