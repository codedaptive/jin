//! signature_report: a signed check's report where the receipt that would stand has no trusted signature (spec s7
//! guard 4).
use receipts::{SignatureStatus, SignedStanding};

use crate::report::{CheckReport, Verdict};

/// `base` unproven, naming the receipt shown and why its signature keeps it from counting, when no receipt answers,
/// one is shown and its signature is not `Valid`; `trust` is the ref the trusted keys in validation/tensile.pub are
/// read at. `None` otherwise: the caller answers from the standing.
pub fn signature_report(base: CheckReport, signed: &SignedStanding, trust: &str) -> Option<CheckReport> {
    if signed.standing.answer.is_some() {
        return None;
    }
    let receipt = &signed.standing.receipt.as_ref()?.receipt;
    let status = signed.signature.as_ref().filter(|status| **status != SignatureStatus::Valid)?;
    Some(CheckReport {
        verdict: Verdict::Unproven,
        receipt: Some(receipt.id.clone()),
        platform: Some(receipt.platform.clone()),
        receipt_verdict: Some(Verdict::Receipt(receipt.outcome.verdict)),
        signature: Some(status.to_string()),
        reason: Some(format!(
            "receipt {} has no trusted signature ({status}): a signed check counts only a receipt signed by a key in \
             validation/tensile.pub at {trust}",
            receipt.id
        )),
        ..base
    })
}
