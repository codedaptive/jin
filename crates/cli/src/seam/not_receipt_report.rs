//! not_receipt_report: a check's answer when its folder under validation/jin/ holds a file that is not a receipt
//! (spec s7): unproven, naming the file.
use crate::report::{CheckReport, Verdict};

/// `base` unproven, its reason each of `problems` as "<file> <what>" joined "; ", and its `not_receipts` their files,
/// in the order given; every other field of `base` kept.
pub(crate) fn not_receipt_report(base: CheckReport, problems: &[checks::Problem]) -> CheckReport {
    let reason = problems.iter().map(|p| format!("{} {}", p.file, p.what)).collect::<Vec<_>>().join("; ");
    CheckReport {
        verdict: Verdict::Unproven,
        reason: Some(reason),
        not_receipts: problems.iter().map(|p| p.file.clone()).collect(),
        ..base
    }
}
