//! failed_beside_dispute: one check's report where a failure stands beside a dispute on another platform (spec s8, s9).
use receipts::Dispute;

use super::disputed_report;
use crate::report::CheckReport;

/// `report`, the report the check gives where an undisputed counted failure stands beside `dispute` (the failure's
/// own report, or an unproven one naming why the failure does not answer), with `dispute` reported too: `tests` are
/// the tests that both passed and failed, and the reason is the one `disputed_report` gives, after any reason
/// `report` already carries (a failed build's first errors) and two spaces. Its verdict, receipt and platform stay as
/// they are.
pub fn failed_beside_dispute(report: CheckReport, dispute: &Dispute, tests: Vec<String>) -> CheckReport {
    let disputed = disputed_report(CheckReport::default(), dispute, tests);
    let reason = match (report.reason.as_deref().filter(|kept| !kept.is_empty()), disputed.reason) {
        (Some(kept), Some(why)) => Some(format!("{kept}  {why}")),
        (_, why) => why,
    };
    CheckReport { disputed: disputed.disputed, reason, ..report }
}
