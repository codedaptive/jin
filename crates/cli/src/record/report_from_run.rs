//! report_from_run: one check's report from the receipt a run wrote or that answered it.
use receipts::{Receipt, Verdict as ReceiptVerdict};

use crate::proof::receipt_report;
use crate::report::CheckReport;

/// `proof::receipt_report(base, receipt)` with whether a receipt `answered` (nothing ran), the `receipt_file` the
/// run wrote, and the run's wall seconds rounded to whole seconds when it ran. A verdict other than proven carries
/// the outcome's reason, when it has one: a failed run's reason is a failed build's first errors (failed tests leave
/// it empty), and a `not available` verdict's reason is the missing tool's name, so it is the tool to install too.
/// Every other field is `receipt_report`'s.
pub fn report_from_run(
    base: CheckReport,
    receipt: &Receipt,
    answered: bool,
    receipt_file: Option<String>,
) -> CheckReport {
    let report = receipt_report(base, receipt);
    let outcome = &receipt.outcome;
    let says_why = outcome.verdict != ReceiptVerdict::Proven && !outcome.reason.is_empty();
    CheckReport {
        answered,
        receipt_file,
        // `as` is the one conversion from a float to an integer; it saturates, so no wall time overflows it.
        ran_seconds: (!answered).then_some(receipt.time.wall_seconds.round() as u64),
        reason: if says_why { Some(outcome.reason.clone()) } else { report.reason.clone() },
        missing_tool: if outcome.verdict == ReceiptVerdict::NotAvailable {
            Some(outcome.reason.clone())
        } else {
            report.missing_tool.clone()
        },
        ..report
    }
}
