//! proof_report: one check's report as the proof at a commit answers it.
use receipts::CheckProof;

use super::receipt_report;
use crate::report::{CheckReport, Verdict};

/// The report of `proof`: the governing receipt's facts over a base of the check's id and the receipt's kind and
/// level. With `sealed`, a receipt that is not of a sealed run does not count: the check is unproven, saying how
/// to make one that does. With no receipt the check is unproven and only its id is known, since the proof carries
/// no declaration.
pub fn proof_report(proof: &CheckProof, sealed: bool) -> CheckReport {
    let Some(receipt) = &proof.receipt else {
        return CheckReport { id: proof.check.clone(), ..CheckReport::default() };
    };
    let base = CheckReport {
        id: proof.check.clone(),
        kind: receipt.check.kind.clone(),
        level: receipt.check.level.clone(),
        ..CheckReport::default()
    };
    if sealed && !receipt.code.sealed {
        return CheckReport {
            verdict: Verdict::Unproven,
            reason: Some(format!(
                "receipt {} is not of a sealed run: tn run --sealed {}",
                receipt.id, proof.check
            )),
            ..base
        };
    }
    receipt_report(base, receipt)
}
