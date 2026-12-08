//! dispute_reply: what `ccjin run` says of a check that two receipts of one platform dispute on its key (spec s9).
//! No sibling unit test: it reads the disputed receipts' test lists from a real directory and store.
//! integration::disputed_verb_tests covers the disputed report and, in
//! run_writes_store_only_failure_beside_other_platform_dispute, a store-only failure written back beside a dispute;
//! proof::failed_beside_dispute_tests covers the report of a failure beside a dispute.
use super::reply_with_receipt::reply_with_receipt;
use crate::proof::{disputed_report, failed_beside_dispute};
use crate::report::CheckReport;
use crate::savings::RunCount;
use receipts::{Answer, Dispute, ReceiptKey, Store, Verdict};

/// The check disputed on `key`, naming the tests the receipts of `dispute` disagree on; a disputed check has no
/// count. When `answer`, the receipt that may answer the check, is an undisputed `failed` one, that failure answers
/// instead and counts as an answer does (`reply_with_receipt`, with `owed` and `parallel`, the check's `parallel`
/// flag), the dispute named beside it. Nothing runs here and no receipt is written here.
pub(super) fn dispute_reply(
    base: CheckReport,
    dispute: &Dispute,
    answer: Option<&Answer>,
    owed: &[String],
    store: &mut Store,
    key: &ReceiptKey,
    parallel: bool,
) -> (CheckReport, Option<RunCount>) {
    let names = store.disputed_tests_in_folder(dispute);
    match answer.filter(|a| a.receipt.outcome.verdict == Verdict::Failed) {
        Some(failed) => {
            let (report, count) = reply_with_receipt(base, &failed.receipt, None, owed, store, key, parallel);
            (failed_beside_dispute(report, dispute, names), count)
        }
        None => (disputed_report(base, dispute, names), None),
    }
}
