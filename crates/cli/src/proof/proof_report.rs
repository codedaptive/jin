//! proof_report: one check's report as the proof at a commit answers it.
use receipts::{CheckProof, Dispute, Narrowing, Standing};

use super::{disputed_report, failed_beside_dispute, receipt_report, standing_report};
use crate::report::{CheckReport, Verdict};
use crate::shell_quote;

/// The report of `proof`, where the check stands at the commit (`standing`) under the caller's `narrowing`, over a
/// base of the check's id and the standing receipt's kind and level. Receipts that disagree on the check's code, with
/// no undisputed counted failure beside them, answer first: the check is disputed (`disputed_report`), never proven,
/// with the tests `disputed_tests` names (none when the dispute was not counted). Else, with `sealed`, a counted
/// receipt that is not of a sealed run does not count: the check is unproven, saying how to make one that does (`ccjin
/// run --sealed` with the check's id quoted as one sh word). Else the standing decides it (`standing_report`); where
/// it does not, a counted receipt that does not answer (broken, hung) shows as itself, and with none the check
/// is unproven and only its id, kind and level are known, since the proof carries no declaration. Where a failure
/// answers beside a dispute on another platform, whichever of these answers still reports the dispute, with the same
/// tests (`failed_beside_dispute`). A `flaky` verdict counts as proven (`flaky_counts`) only where the standing counts
/// its receipt: the check's `flaky_ok` or the caller's `--flaky-ok` (spec s9, s12); a flaky receipt the proof stands on
/// without the standing answering is one where flaky does not count.
pub fn proof_report(
    proof: &CheckProof,
    standing: &Standing,
    narrowing: &Narrowing,
    sealed: bool,
    disputed_tests: &dyn Fn(&Dispute) -> Vec<String>,
) -> CheckReport {
    let shown = standing.receipt.as_ref().map(|stood| &stood.receipt);
    let base = CheckReport {
        id: proof.check.clone(),
        kind: shown.map(|receipt| receipt.check.kind.clone()).unwrap_or_default(),
        level: shown.and_then(|receipt| receipt.check.level.clone()),
        here: narrowing.here.is_some(),
        ..CheckReport::default()
    };
    if let (Some(dispute), None) = (&standing.dispute, &standing.answer) {
        return disputed_report(base, dispute, disputed_tests(dispute));
    }
    let report = proof
        .receipt
        .as_ref()
        .filter(|receipt| sealed && !receipt.code.sealed)
        .map(|receipt| CheckReport {
            verdict: Verdict::Unproven,
            reason: Some(format!(
                "receipt {} is not of a sealed run: ccjin run --sealed {}",
                receipt.id,
                shell_quote(&proof.check)
            )),
            ..base.clone()
        })
        .or_else(|| standing_report(base.clone(), standing, narrowing))
        .unwrap_or_else(|| match &proof.receipt {
            Some(receipt) => receipt_report(base, receipt),
            None => CheckReport { verdict: Verdict::Unproven, ..base },
        });
    let flaky_counts = report.verdict == Verdict::Receipt(receipts::Verdict::Flaky)
        && standing.counts
        && standing.answer.as_ref().is_some_and(|answer| report.receipt.as_ref() == Some(&answer.receipt.id));
    let report = CheckReport { flaky_counts, ..report };
    match &standing.dispute {
        Some(dispute) => failed_beside_dispute(report, dispute, disputed_tests(dispute)),
        None => report,
    }
}
