//! `stood_still`: a run's outcome, given whether the code it covered changed while it ran (spec s11).

use receipts::{Outcome, Verdict};

/// `outcome` as it is when the covered-code hash `before` the run equals the one `after` it. When they differ the
/// run says nothing about either version of the code, so it is `broken` with the reason "covered code changed
/// during the run", keeping the run's exit code.
pub(crate) fn stood_still(outcome: Outcome, before: &str, after: &str) -> Outcome {
    if before == after {
        return outcome;
    }
    Outcome {
        verdict: Verdict::Broken,
        reason: "covered code changed during the run".to_string(),
        exit_code: outcome.exit_code,
    }
}
