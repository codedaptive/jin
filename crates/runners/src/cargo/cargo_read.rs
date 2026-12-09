//! `cargo_read`: the cargo runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `cargo_verdict` and `read_tests`, each tested, and is proved by
//! `run/exited_verdict_tests.rs`.

use receipts::Outcome;

use super::cargo_verdict::cargo_verdict;
use super::read_tests::read_tests;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a cargo run from its log, exit code, `broken_when` phrases and the cargo home an ordinary run uses
/// (named in an offline run's reason when there is one), and its test entries, read from the log once and given to
/// the verdict.
pub(crate) fn cargo_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    let entries = read_tests(left.log);
    (cargo_verdict(left.log, &entries, Some(left.code), left.broken_when, left.cargo_home), entries)
}
