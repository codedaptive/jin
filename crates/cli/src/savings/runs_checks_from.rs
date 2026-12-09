use super::{RunCount, RunsCheck};
use crate::report::{verdict_word, CheckReport};

/// One `RunsCheck` per report, in order. Its start and wall come from the first count for the same check and
/// receipt; a report with no such count (no receipt, or an answer the call did not count) has neither.
pub fn runs_checks_from(reports: &[CheckReport], counts: &[RunCount]) -> Vec<RunsCheck> {
    reports
        .iter()
        .map(|report| {
            let count = counts
                .iter()
                .find(|c| c.check == report.id && report.receipt.as_deref() == Some(c.receipt.as_str()));
            RunsCheck {
                check: report.id.clone(),
                receipt: report.receipt.clone(),
                answered: report.answered,
                verdict: verdict_word(report.verdict).to_string(),
                started_ms: count.map(|c| c.started_ms),
                wall_seconds: count.and_then(|c| c.wall_seconds),
            }
        })
        .collect()
}
