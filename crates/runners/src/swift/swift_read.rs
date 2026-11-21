//! `swift_read`: the swift runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `swift_verdict` and `read_tests`, each tested, and is proved by the zone test
//! `tests/run_check/swift.rs`.

use receipts::Outcome;

use super::read_tests::read_tests;
use super::swift_verdict::swift_verdict;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a swift run from its logged output, exit code and `broken_when` phrases, and its test entries.
pub(crate) fn swift_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    (swift_verdict(left.output, Some(left.code), left.broken_when), read_tests(left.output))
}
