//! `cargo_read`: the cargo runner's reading of a run that exited.
//!
//! No sibling unit tests: it joins `cargo_verdict` and `read_tests`, each tested, and is proved by
//! `run/exited_verdict_tests.rs`.

use receipts::Outcome;

use super::cargo_verdict::cargo_verdict;
use super::read_tests::read_tests;
use crate::runner::RunLeft;
use crate::TestEntry;

/// The outcome of a cargo run from its logged output, exit code and `broken_when` phrases, and its test entries.
pub(crate) fn cargo_read(left: RunLeft<'_>) -> (Outcome, Vec<TestEntry>) {
    (cargo_verdict(left.output, Some(left.code), left.broken_when), read_tests(left.output))
}
