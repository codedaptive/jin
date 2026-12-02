use receipts::Outcome;

use super::pytest_verdict::pytest_verdict;
use super::read_tests::read_tests;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a pytest run from its logged output, exit code and `broken_when` phrases, and its test entries.
/// pytest is read from its output alone, so `left.results` is not read.
pub(crate) fn pytest_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    (pytest_verdict(left.output, left.code, left.broken_when), read_tests(left.output))
}
