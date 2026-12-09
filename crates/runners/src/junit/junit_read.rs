//! `junit_read`: the junit runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `read_junit` and `junit_verdict`, each tested, and is proved by
//! `run/exited_verdict_tests.rs`.

use receipts::Outcome;

use super::junit_verdict::junit_verdict;
use super::read_junit::read_junit;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome and test entries of a JUnit run from its results file, read as it streams, or why it could not be
/// opened; `None`, no file opened at all, is `broken` like an unreadable one (spec s10). Its `broken_when` phrases
/// are looked for in the run's log. The outcome's exit code is the run's.
pub(crate) fn junit_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    let read = left
        .results
        .unwrap_or_else(|| Err("no results file was read".to_string()))
        .and_then(read_junit);
    let outcome = junit_verdict(&read, Some(left.code), left.log, left.broken_when);
    (outcome, read.unwrap_or_default())
}
