//! `ReadRun`: the runner's reading of a run that exited.
//!
//! No sibling unit tests: a type alias holds no logic.

use super::run_left::RunLeft;
use crate::TestEntry;

/// Reads what an exited run left into its outcome and one entry per test.
pub(crate) type ReadRun = fn(RunLeft<'_>) -> (receipts::Outcome, Vec<TestEntry>);
