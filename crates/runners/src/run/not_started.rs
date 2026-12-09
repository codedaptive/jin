//! `not_started`: the `CheckRun` of a run that never started.
//!
//! No sibling unit tests: it holds no logic; `tests/run_check` reads the runs it builds.

use receipts::Outcome;

use super::CheckRun;

/// A run that never started, after the covered code was hashed to `code_before` or could not be.
pub(crate) fn not_started(outcome: Outcome, code_before: Option<String>) -> CheckRun {
    CheckRun {
        outcome,
        entries: Vec::new(),
        tests_not_counted: false,
        report: None,
        code_before,
        code_after: None,
        missing: Vec::new(),
        results_file: None,
        moved_results: None,
    }
}
