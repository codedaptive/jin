//! `go_read`: the go runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `go_verdict` and `read_tests`, each tested, and is proved by the zone test
//! `tests/run_check/go.rs`.

use receipts::Outcome;

use super::go_verdict::go_verdict;
use super::read_tests::read_tests;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a go run from its logged output, exit code and `broken_when` phrases, and its test entries.
pub(crate) fn go_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    (go_verdict(left.output, Some(left.code), left.broken_when), read_tests(left.output))
}
