//! `not_run`: the run a reproduction gives when it stopped before starting the check (spec s14).
//!
//! No sibling unit tests: it only fills a struct; the bad-commit cases in `tests/run_check/reproduce.rs` prove it.

use receipts::{Outcome, Verdict};

use crate::run::CheckRun;

/// A reproduction that stopped before the run: `broken` with `reason`, nothing started.
pub(crate) fn not_run(reason: String) -> CheckRun {
    CheckRun {
        outcome: Outcome { verdict: Verdict::Broken, reason, exit_code: None },
        entries: Vec::new(),
        tests_not_counted: false,
        report: None,
        code_before: None,
        code_after: None,
        missing: Vec::new(),
        results_file: None,
        moved_results: None,
    }
}
