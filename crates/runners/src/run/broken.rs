//! `broken`: the `broken` outcome a run gives when it cannot be started or read.
//!
//! No sibling unit tests: it holds no logic; `tests/run_check` reads the outcomes it builds.

use receipts::{Outcome, Verdict};

/// The `broken` outcome with `reason`, keeping `exit_code`.
pub(crate) fn broken(reason: String, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict: Verdict::Broken, reason, exit_code }
}
