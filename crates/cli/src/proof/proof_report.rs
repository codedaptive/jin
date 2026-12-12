use receipts::{CheckProof, Dispute, Narrowing, Standing};

use super::{disputed_report, failed_beside_dispute, receipt_report, standing_report};
use crate::report::{CheckReport, Verdict};
use crate::shell_quote;

pub fn proof_report(
    proof: &CheckProof,
    standing: &Standing,
    narrowing: &Narrowing,
    sealed: bool,
    disputed_tests: &dyn Fn(&Dispute) -> Vec<String>,
    store_stands: bool,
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
        .or_else(|| standing_report(base.clone(), standing, narrowing, store_stands))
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
