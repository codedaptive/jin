//! `not_available`: the `not available` outcome of a run that needs what is not there.
//!
//! No sibling unit tests: it holds no logic; `tests/run_check` reads the outcomes it builds.

use receipts::{Outcome, Verdict};

/// The `not available` outcome naming `tool`.
pub(crate) fn not_available(tool: String) -> Outcome {
    Outcome { verdict: Verdict::NotAvailable, reason: tool, exit_code: None }
}
