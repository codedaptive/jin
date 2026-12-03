//! report_from_run: one check's report from the receipt a run wrote or that answered it.
use receipts::{receipt_times, DurationWord, Receipt, TimeAnswer, Verdict as ReceiptVerdict};

use crate::proof::receipt_report;
use crate::report::CheckReport;

/// `proof::receipt_report(base, receipt)` with whether a receipt `answered` (nothing ran), the `receipt_file` the
/// run wrote, and, when it ran, its wall time as `receipts::receipt_times` answers it: the seconds rounded to whole
/// seconds and `measured` when measured, else no seconds and the word that says why. A verdict other than a pass
/// (proven, or flaky where flaky counts for the check: `base.flaky_counts`, spec s9) carries the outcome's reason,
/// when it has one: a failed run's reason is a failed build's first errors (failed
/// tests leave it empty), and a `not available` verdict's reason is the missing tool's name, so it is the tool to
/// install too.
/// Every other field is `receipt_report`'s.
pub fn report_from_run(
    base: CheckReport,
    receipt: &Receipt,
    answered: bool,
    receipt_file: Option<String>,
) -> CheckReport {
    let pass = match receipt.outcome.verdict {
        ReceiptVerdict::Proven => true,
        ReceiptVerdict::Flaky => base.flaky_counts,
        _ => false,
    };
    let report = receipt_report(base, receipt);
    let outcome = &receipt.outcome;
    let says_why = !pass && !outcome.reason.is_empty();
    let ran = (!answered).then(|| receipt_times(receipt).wall);
    CheckReport {
        answered,
        receipt_file,
        ran_seconds: ran.and_then(|wall| match wall {
            // `as` is the one conversion from a float to an integer; it saturates, so no wall time overflows it.
            TimeAnswer::Measured(s) => Some(s.round() as u64),
            _ => None,
        }),
        ran_duration: ran.map(duration_word),
        reason: if says_why { Some(outcome.reason.clone()) } else { report.reason.clone() },
        missing_tool: if outcome.verdict == ReceiptVerdict::NotAvailable {
            Some(outcome.reason.clone())
        } else {
            report.missing_tool.clone()
        },
        ..report
    }
}

/// The word for a wall time: `measured` for a number, else the answer's own word.
fn duration_word(wall: TimeAnswer) -> DurationWord {
    match wall {
        TimeAnswer::Measured(_) => DurationWord::Measured,
        TimeAnswer::Pending => DurationWord::Pending,
        TimeAnswer::NotObserved => DurationWord::NotObserved,
        TimeAnswer::NotApplicable => DurationWord::NotApplicable,
        TimeAnswer::InvalidOrder => DurationWord::InvalidOrder,
    }
}
