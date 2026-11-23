//! dispute_reason: the sentence that names the receipts of a dispute (spec s9).
use receipts::{verdict_label, Dispute};

/// Each receipt of `dispute` in its order with its verdict and platform:
/// `receipts <id> (<verdict>, <platform>), <id> (<verdict>, <platform>) disagree on this code`.
pub fn dispute_reason(dispute: &Dispute) -> String {
    let named: Vec<String> = dispute
        .receipts
        .iter()
        .map(|r| format!("{} ({}, {})", r.id, verdict_label(r.outcome.verdict), r.platform))
        .collect();
    format!("receipts {} disagree on this code", named.join(", "))
}
