//! `swift_read`: the swift runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `swift_verdict` and `read_tests`, each tested, and is proved by the zone test
//! `tests/run_check/swift.rs`.

use receipts::Outcome;

use super::read_tests::read_tests;
use super::swift_verdict::swift_verdict;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a swift run from its log, exit code and `broken_when` phrases, and its test entries: the entries
/// are read once and handed to the verdict; each reader reads the log line by line in passes of its own, never
/// holding it.
pub(crate) fn swift_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    let entries = read_tests(left.log);
    (swift_verdict(left.log, Some(left.code), left.broken_when, &entries), entries)
}
