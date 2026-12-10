//! `stood_still`: a run's outcome, given whether the code it covered changed while it ran
//! (spec s8, "The code must have stood still").

use receipts::{Outcome, Verdict};

/// `outcome` as it is when the covered-code hash `before` the run equals the one `after` it. When they differ the
/// run says nothing about either version of the code, so it is `broken`, keeping the run's exit code, with a reason
/// that names the covered paths `changed` gives (`changed_reason`). The hashes decide; `changed` is called only when
/// they differ.
pub(crate) fn stood_still(
    outcome: Outcome,
    before: &str,
    after: &str,
    changed: impl FnOnce() -> Vec<String>,
) -> Outcome {
    if before == after {
        return outcome;
    }
    Outcome { verdict: Verdict::Broken, reason: changed_reason(&changed()), exit_code: outcome.exit_code }
}

/// "covered code changed during the run", then `: ` and the first three `paths` joined by `, `, with ` and <N> more`
/// when there are more than three; the plain phrase when `paths` is empty.
fn changed_reason(paths: &[String]) -> String {
    const REASON: &str = "covered code changed during the run";
    let shown = paths.iter().take(3).map(String::as_str).collect::<Vec<_>>().join(", ");
    match paths.len() {
        0 => REASON.to_owned(),
        1..=3 => format!("{REASON}: {shown}"),
        count => format!("{REASON}: {shown} and {} more", count - 3),
    }
}
