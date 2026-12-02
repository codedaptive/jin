//! failed_beside_dispute: one check's report where a failure stands beside a dispute on another platform (spec s8, s9).
use receipts::Dispute;

use super::disputed_report;
use crate::report::CheckReport;

/// `report`, the report the check gives where an undisputed counted failure stands beside `dispute` (the failure's
/// own report, or an unproven one naming why the failure does not answer), with `dispute` reported too: `tests` are
/// the tests that both passed and failed. The reason is, joined by two spaces: any reason `report` already carries (a
/// failed build's first errors); when `tests` is not empty, `<tests joined ", "> passed and failed on this code`;
/// then the reason `disputed_report` gives. Its verdict, receipt and platform stay as they are.
pub fn failed_beside_dispute(report: CheckReport, dispute: &Dispute, tests: Vec<String>) -> CheckReport {
    let named = (!tests.is_empty()).then(|| format!("{} passed and failed on this code", tests.join(", ")));
    let disputed = disputed_report(CheckReport::default(), dispute, tests);
    let reason = [report.reason.filter(|kept| !kept.is_empty()), named, disputed.reason]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("  ");
    CheckReport { disputed: disputed.disputed, reason: Some(reason), ..report }
}
