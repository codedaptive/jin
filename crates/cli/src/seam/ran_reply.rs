//! ran_reply: what `ccjin run` says of a check it runs under the folder's lock (spec s7, s11). No sibling unit test:
//! it runs the check and writes its receipt into a real store; its tests are the integration group's
//! seam::run_one_integration and integration::run_verb_answer_tests.
use super::not_run_by_name::not_run_by_name;
use super::reply_with_receipt::reply_with_receipt;
use super::run_locked::run_locked;
use super::run_plan::RunPlan;
use super::shared_folder::shared_folder;
use super::with_receipt_parts::with_receipt_parts;
use crate::record::{report_from_run, run_count_of};
use crate::report::{CheckReport, Verdict};
use crate::savings::RunCount;
use receipts::{Answer, Receipt, ReceiptKey, RunAnswer, Store};

/// The reply once `plan` runs on `key` (`run_locked`), over `base`. A run of this call reports its receipt, the file
/// it wrote in validation/jin/ when it was shared there (relative to `plan.top`, in the folder `shared_folder`
/// finds), and the tests asked for by name that did not run (`not_run_by_name`); the first run's receipt answers a
/// caller that waited for it. Either goes through `reply_with_receipt`, with `owed`, unless `over` gives another named
/// platform's receipt that makes the check's verdict over this machine's (`other_platform_verdict`): then that receipt
/// answers the check, as `reply_with_receipt` gives it, and a run of this call keeps its own candidate count and names
/// the file its own receipt was written to. A run
/// that cannot be made leaves the check broken, with why, and no count.
pub(super) fn ran_reply(
    base: CheckReport,
    plan: RunPlan<'_>,
    owed: &[String],
    store: &mut Store,
    key: &ReceiptKey,
    over: &dyn Fn(&Receipt) -> Option<Answer>,
) -> (CheckReport, Option<RunCount>) {
    let check = plan.check;
    let top = plan.top;
    match run_locked(store, key, plan) {
        (Ok(RunAnswer::Ran { receipt, published }), unrun) => {
            let file = published
                .shared
                .then(|| shared_folder(store, top, &receipt.id))
                .flatten()
                .map(|folder| format!("{folder}/{}.json", receipt.id));
            if let Some(other) = over(&receipt) {
                let (report, _) = reply_with_receipt(base, &other.receipt, None, owed, store, key);
                return (CheckReport { receipt_file: file, ..report }, Some(run_count_of(&receipt, true)));
            }
            let report = not_run_by_name(report_from_run(base.clone(), &receipt, false, file), &unrun, &check.id);
            let ran = with_receipt_parts(report, store);
            reply_with_receipt(base, &receipt, Some(ran), owed, store, key)
        }
        (Ok(RunAnswer::AnsweredByFirst(receipt)), _) => {
            let shown = over(&receipt).map_or(receipt, |other| other.receipt);
            reply_with_receipt(base, &shown, None, owed, store, key)
        }
        (Err(error), _) => {
            let reason = Some(error.to_string());
            (CheckReport { verdict: Verdict::Receipt(receipts::Verdict::Broken), reason, ..base }, None)
        }
    }
}
