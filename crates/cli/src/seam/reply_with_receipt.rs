//! reply_with_receipt: what `ccjin run` says of a check that a receipt stands for (spec s7, s12). No sibling unit test:
//! it writes into a real store; its tests are the integration group's integration::run_verb_answer_tests and
//! integration::platform_verb_tests.
use super::run_locked::WAIT_LINE_EVERY;
use super::say_waiting::say_waiting;
use super::with_receipt_parts::with_receipt_parts;
use crate::proof::owed_report;
use crate::record::{report_from_run, run_count_of};
use crate::report::CheckReport;
use crate::savings::RunCount;
use receipts::{current_platform, Receipt, ReceiptKey, Store, Verdict};
use std::io::Write;

/// The reply when `receipt` stands for the check on `key`: `ran` is the report of the run that wrote it, `None` when
/// it answers. A passing receipt (proven, or flaky where flaky counts for the check: `base.flaky_counts`, spec s9)
/// while a platform in `owed` other than this one has no proof is unproven, naming each
/// (`owed_report`, over the run's report when it ran); in that case a run keeps its candidate count and its
/// receipt, and an answer gives no count and removes nothing. Any other receipt gives `ran` with its candidate count,
/// or answers with one (`ran` false) after this platform's older agreeing receipts are removed under the folder's
/// lock (spec s7); when they cannot be, it says so on stderr and the answer stands. `verb_run` credits a candidate
/// count once per session.
pub(crate) fn reply_with_receipt(
    base: CheckReport,
    receipt: &Receipt,
    ran: Option<CheckReport>,
    owed: &[String],
    store: &mut Store,
    key: &ReceiptKey,
) -> (CheckReport, Option<RunCount>) {
    let here = current_platform();
    let owed: Vec<String> = owed.iter().filter(|platform| **platform != here).cloned().collect();
    let count = ran.is_some().then(|| run_count_of(receipt, true));
    let pass = match receipt.outcome.verdict {
        Verdict::Proven => true,
        Verdict::Flaky => base.flaky_counts,
        _ => false,
    };
    if pass && !owed.is_empty() {
        // After a run its own report is the base, so the file it wrote, what it replaced and settled and its numbers stay.
        return (owed_report(ran.unwrap_or(base), Some(receipt), &owed), count);
    }
    match ran {
        Some(report) => (report, count),
        None => answered(base, receipt, store, key),
    }
}

/// `receipt` answering the check, after any older agreeing receipts for `key` are removed under the folder's lock.
fn answered(
    base: CheckReport,
    receipt: &Receipt,
    store: &mut Store,
    key: &ReceiptKey,
) -> (CheckReport, Option<RunCount>) {
    if let Err(error) = store.remove_agreeing_locked(&receipt.check.id, key, WAIT_LINE_EVERY, &mut say_waiting) {
        // A line that cannot be written to stderr changes nothing about the answer.
        let _ = writeln!(std::io::stderr(), "ccjin: cannot remove the receipts and test lists the answer makes redundant: {error}");
    }
    let report = with_receipt_parts(report_from_run(base, receipt, true, None), &|id| store.full_receipt(id));
    (report, Some(run_count_of(receipt, false)))
}
