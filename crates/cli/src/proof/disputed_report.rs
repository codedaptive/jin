//! disputed_report: one check's report when the receipts that match its code disagree (spec s9).
use receipts::{verdict_label, Dispute};

use crate::report::{CheckReport, Verdict};

/// `base` as disputed: `tests` are the tests that both passed and failed, no receipt is shown, and the reason names
/// each receipt of `dispute` in its order with its verdict and platform:
/// `receipts <id> (<verdict>, <platform>), <id> (<verdict>, <platform>) disagree on this code`.
pub fn disputed_report(base: CheckReport, dispute: &Dispute, tests: Vec<String>) -> CheckReport {
    let named: Vec<String> = dispute
        .receipts
        .iter()
        .map(|r| format!("{} ({}, {})", r.id, verdict_label(r.outcome.verdict), r.platform))
        .collect();
    CheckReport {
        verdict: Verdict::Disputed,
        disputed: tests,
        receipt: None,
        reason: Some(format!("receipts {} disagree on this code", named.join(", "))),
        ..base
    }
}
