use receipts::Outcome;

use super::pytest_verdict::pytest_verdict;
use super::read_tests::read_tests;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a pytest run from its log, exit code and `broken_when` phrases, and its test entries, read once
/// and handed to the verdict. pytest is read from its log alone, so `left.results` is not read.
pub(crate) fn pytest_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    let entries = read_tests(left.log);
    (pytest_verdict(left.log, left.code, left.broken_when, &entries), entries)
}
