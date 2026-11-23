//! proof_report: one check's report as the proof at a commit answers it.
use receipts::{CheckProof, Dispute, Narrowing, SignedStanding};

use super::{disputed_report, failed_beside_dispute, receipt_report, signature_report, standing_report};
use crate::report::{CheckReport, Verdict};

/// The report of `proof`, where the check stands at the commit under the caller's `narrowing` (`signed`, with the
/// standing receipt's signature), over a base of the check's id and the standing receipt's kind and level. Receipts
/// that disagree on the check's code, with no undisputed counted failure beside them, answer first: the check is
/// disputed (`disputed_report`), never proven, with the tests `disputed_tests` names and no signature word, since no
/// single receipt stands. Else, with `sealed`, a counted receipt that is not of a sealed run does not count: the check
/// is unproven, saying how to make one that does. For a check marked signed (`check_signed`), a receipt shown without
/// a trusted signature keeps it unproven (`signature_report`, naming `trust`, the ref the trusted keys are read at),
/// and every later answer carries the shown receipt's signature word. Else the standing decides it
/// (`standing_report`); where it does not, a counted receipt that does not answer (broken, hung) shows as itself, and
/// with none the check is unproven and only its id, kind and level are known, since the proof carries no declaration.
/// Where a failure answers beside a dispute on another platform, whichever of these answers still reports the
/// dispute, with the same tests (`failed_beside_dispute`).
pub fn proof_report(
    proof: &CheckProof,
    signed: &SignedStanding,
    narrowing: &Narrowing,
    sealed: bool,
    check_signed: bool,
    trust: &str,
    disputed_tests: &dyn Fn(&Dispute) -> Vec<String>,
) -> CheckReport {
    let standing = &signed.standing;
    let shown = standing.receipt.as_ref().map(|stood| &stood.receipt);
    let unsigned = CheckReport {
        id: proof.check.clone(),
        kind: shown.map(|receipt| receipt.check.kind.clone()).unwrap_or_default(),
        level: shown.and_then(|receipt| receipt.check.level.clone()),
        here: narrowing.here.is_some(),
        ..CheckReport::default()
    };
    if let (Some(dispute), None) = (&standing.dispute, &standing.answer) {
        return disputed_report(unsigned, dispute, disputed_tests(dispute));
    }
    let base = CheckReport {
        signature: signed.signature.as_ref().filter(|_| check_signed).map(ToString::to_string),
        ..unsigned
    };
    let report = proof
        .receipt
        .as_ref()
        .filter(|receipt| sealed && !receipt.code.sealed)
        .map(|receipt| CheckReport {
            verdict: Verdict::Unproven,
            reason: Some(format!("receipt {} is not of a sealed run: tn run --sealed {}", receipt.id, proof.check)),
            ..base.clone()
        })
        .or_else(|| check_signed.then(|| signature_report(base.clone(), signed, trust)).flatten())
        .or_else(|| standing_report(base.clone(), standing, narrowing))
        .unwrap_or_else(|| match &proof.receipt {
            Some(receipt) => receipt_report(base, receipt),
            None => CheckReport { verdict: Verdict::Unproven, ..base },
        });
    match &standing.dispute {
        Some(dispute) => failed_beside_dispute(report, dispute, disputed_tests(dispute)),
        None => report,
    }
}
