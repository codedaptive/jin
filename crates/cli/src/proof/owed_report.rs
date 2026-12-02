//! owed_report: one check's report when a platform it names has no proof (spec s12).
use receipts::Receipt;

use super::receipt_report;
use crate::report::{CheckReport, Verdict};

/// `base` unproven because each platform in `owed` has no proof of its own, with `owed` kept as the report's own,
/// naming `receipt`, the platform it was made on and its flaky tests when one is given:
/// `no proof from <owed joined ", ">: each platform the check names needs its own receipt`.
pub fn owed_report(base: CheckReport, receipt: Option<&Receipt>, owed: &[String]) -> CheckReport {
    let report = CheckReport {
        verdict: Verdict::Unproven,
        reason: Some(format!("no proof from {}: each platform the check names needs its own receipt", owed.join(", "))),
        owed: owed.to_vec(),
        ..base
    };
    match receipt {
        Some(receipt) => CheckReport {
            receipt: Some(receipt.id.clone()),
            platform: Some(receipt.platform.clone()),
            flaky: receipt_report(CheckReport::default(), receipt).flaky,
            ..report
        },
        None => report,
    }
}
