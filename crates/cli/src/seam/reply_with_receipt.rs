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
/// or answers with one (`ran` false) after `remove_agreeing_locked_parallel` removes the check's older receipts of
/// this platform, of any key and scope (`not available` aside), whose build signature does not check (for a reach
/// receipt, whose base receipt is not validly signed) when a newer valid one of this platform is kept for `key`, and
/// the test lists no receipt names (spec s7). When the check is parallel (`parallel`, its `parallel` flag), the
/// removal takes only the check's lock, then the index lock, so it does not wait for other checks in the folder;
/// otherwise it takes the folder's lock first (spec s11). When they cannot be removed, it says so on stderr and the
/// answer stands. `verb_run` credits a candidate count once per session or working folder.
pub(crate) fn reply_with_receipt(
    base: CheckReport,
    receipt: &Receipt,
    ran: Option<CheckReport>,
    owed: &[String],
    store: &mut Store,
    key: &ReceiptKey,
    parallel: bool,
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
        // After a run its own report is the base, so the file it wrote, what it replaced and settled and its numbers
        // stay.
        return (owed_report(ran.unwrap_or(base), Some(receipt), &owed), count);
    }
    match ran {
        Some(report) => (report, count),
        None => answered(base, receipt, store, key, parallel),
    }
}

/// `receipt` answering the check, after `remove_agreeing_locked_parallel` removes the check's older receipts of this
/// platform, of any key and scope (`not available` aside), whose build signature does not check (for a reach receipt,
/// whose base receipt is not validly signed) when a newer valid one of this platform is kept for `key`, and the test
/// lists no receipt names. When the check is parallel (`parallel`, its `parallel` flag), the removal takes only the
/// check's lock, then the index lock, so it does not wait for other checks in the folder; otherwise it takes the
/// folder's lock first (spec s11).
fn answered(
    base: CheckReport,
    receipt: &Receipt,
    store: &mut Store,
    key: &ReceiptKey,
    parallel: bool,
) -> (CheckReport, Option<RunCount>) {
    if let Err(error) =
        store.remove_agreeing_locked_parallel(&receipt.check.id, key, parallel, WAIT_LINE_EVERY, &mut say_waiting)
    {
        // A line that cannot be written to stderr changes nothing about the answer.
        let _ = writeln!(
            std::io::stderr(),
            "ccjin: cannot remove this check's older receipts on this platform whose build signature does not check, \
             or the test lists no receipt names: {error}"
        );
    }
    let report = with_receipt_parts(report_from_run(base, receipt, true, None), &|id| store.full_receipt(id));
    (report, Some(run_count_of(receipt, false)))
}
