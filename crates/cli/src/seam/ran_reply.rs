//! ran_reply: what `ccjin run` says of a check it runs under its run locks (spec s7, s11). The run itself writes
//! its receipt into a real store, so it is tested in the integration group's seam::run_one_integration and
//! integration::run_verb_answer_tests; the arm where another platform's receipt decides is driven by
//! integration::platform_verb_tests. The broken reply of a run that could not be made is `broken_reply`'s, tested in
//! broken_reply_tests; the arm that gives it with a moved results file is driven by
//! integration::broken_run_moved_results_tests.
use super::broken_reply::broken_reply;
use super::moved_results_text::moved_results_text;
use super::not_run_by_name::not_run_by_name;
use super::outside_reads::OutsideReads;
use super::reply_with_receipt::reply_with_receipt;
use super::run_locked::run_locked;
use super::run_plan::RunPlan;
use super::shared_folder::shared_folder;
use super::with_receipt_parts::with_receipt_parts;
use crate::record::{report_from_run, run_count_of};
use crate::report::CheckReport;
use crate::savings::RunCount;
use receipts::{Answer, Receipt, ReceiptKey, RunAnswer, Store};

/// The reply once `plan` runs on `key` (`run_locked`, which reads the outside inputs anew from `reads`), over `base`.
/// A run of this call reports its receipt, the file it wrote in validation/jin/ when it was shared there (relative
/// to `plan.top`, in the folder `shared_folder` finds), and the tests asked for by name that did not run
/// (`not_run_by_name`); the first run's receipt answers a caller that waited for it. Either goes through
/// `reply_with_receipt`, with `owed`, unless `over` gives another named platform's receipt that makes the check's
/// verdict over this machine's (`other_platform_verdict`): then that receipt answers the check, as
/// `reply_with_receipt` gives it, and a run of this call keeps its own candidate count, names the file its own receipt
/// was written to and carries its own wall time (`ran_seconds` and `ran_duration`, as `report_from_run` gives them
/// for this machine's receipt), so the reply says which receipt decides and how long this machine's part ran. A run
/// of this call also names, either way, where it moved an earlier results file, relative to `plan.top`
/// (`moved_results_text`); a caller answered by the first run's receipt names none. A run that cannot be made gets
/// `broken_reply`: the check broken, with why, naming any earlier results file it moved, and no count.
pub(super) fn ran_reply(
    base: CheckReport,
    plan: RunPlan<'_, '_>,
    owed: &[String],
    store: &mut Store,
    key: &ReceiptKey,
    over: &dyn Fn(&Receipt) -> Option<Answer>,
    reads: &mut OutsideReads,
) -> (CheckReport, Option<RunCount>) {
    let check = plan.check;
    let top = plan.top;
    match run_locked(store, key, plan, reads) {
        (Ok(RunAnswer::Ran { receipt, published }), unrun, moved) => {
            let moved_results = moved_results_text(moved.as_deref(), top);
            let file = published
                .shared
                .then(|| shared_folder(store, top, &receipt.id))
                .flatten()
                .map(|folder| format!("{folder}/{}.json", receipt.id));
            if let Some(other) = over(&receipt) {
                let here = report_from_run(base.clone(), &receipt, false, None);
                let (report, _) = reply_with_receipt(base, &other.receipt, None, owed, store, key, check.parallel);
                let report = CheckReport {
                    receipt_file: file,
                    moved_results,
                    ran_seconds: here.ran_seconds,
                    ran_duration: here.ran_duration,
                    ..report
                };
                return (report, Some(run_count_of(&receipt, true)));
            }
            let report = not_run_by_name(report_from_run(base.clone(), &receipt, false, file), &unrun, &check.id);
            let ran = with_receipt_parts(report, &|id| store.full_receipt(id));
            let (report, count) = reply_with_receipt(base, &receipt, Some(ran), owed, store, key, check.parallel);
            (CheckReport { moved_results, ..report }, count)
        }
        (Ok(RunAnswer::AnsweredByFirst(receipt)), _, _) => {
            let shown = over(&receipt).map_or(receipt, |other| other.receipt);
            reply_with_receipt(base, &shown, None, owed, store, key, check.parallel)
        }
        (Err(error), _, moved) => broken_reply(base, &error, moved, top),
    }
}
