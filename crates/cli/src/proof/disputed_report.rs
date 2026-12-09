//! disputed_report: one check's report when the receipts that match its code disagree (spec s9).
use receipts::Dispute;

use super::{dispute_not_counted, dispute_reason};
use crate::report::{CheckReport, Verdict};

/// `base` as disputed: `tests` are the tests that both passed and failed, no receipt is shown, and the reason names
/// each receipt of `dispute` in its order with its verdict and platform (`dispute_reason`), and it is not counted when
/// any of those receipts' tests were not counted (`dispute_not_counted`, spec s10).
pub fn disputed_report(base: CheckReport, dispute: &Dispute, tests: Vec<String>) -> CheckReport {
    CheckReport {
        verdict: Verdict::Disputed,
        disputed: tests,
        not_counted: dispute_not_counted(dispute),
        receipt: None,
        reason: Some(dispute_reason(dispute)),
        ..base
    }
}
