//! `vitest_read`: the vitest runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `vitest_verdict` and `read_tests`, each tested, and is proved by
//! `tests/run_check/vitest.rs`, which reads runs through the registry.

use receipts::Outcome;

use super::read_tests::read_tests;
use super::vitest_verdict::vitest_verdict;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a vitest run from its log, exit code and `broken_when` phrases, and its test entries, read once
/// and handed to the verdict.
pub(crate) fn vitest_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    let entries = read_tests(left.log);
    (vitest_verdict(left.log, Some(left.code), left.broken_when, &entries), entries)
}
