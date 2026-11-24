use crate::key::ReceiptKey;
use crate::lookup::{standing_for_key, CheckRules, Narrowing};
use crate::receipt::{shared_scope, Receipt, StoredReceipt};

/// The receipt that governs `key` among a commit's receipts, under the check's `rules` and only the build rules of
/// `narrowing` (spec s12): its `build` and `require_signature`; its `here`, `max_age_ms`, `now_ms` and `reach_ok` are
/// not read, so no platform, age or reach narrowing applies. With both build rules off, no receipt is refused for
/// its build or signature; with one on, a platform whose newest attempt `narrowing_admits` refuses is absent, and its
/// older receipts are not reached. The governing receipt is the one the check stands on (`standing_for_key`) when
/// that counts, else none. Each receipt is taken in the directory with the scope its own text gives (`shared_scope`):
/// a reach receipt (selection `reach` or a reach member) has scope `Reach` and, with no `reach_ok` here, never
/// counts, so it never governs; every other is a whole run.
///
/// So only a platform the check counts takes part; a check naming platforms needs a proof from each, and while one
/// is absent or does not answer, only an attempt that is not proven can govern. A dispute is within one platform:
/// when one platform holds a `proven` and a `failed` receipt, none governs, unless a counted platform that does not
/// dispute has a newest attempt that failed: that one governs, naming its platform. Across platforms such a newest
/// `failed` governs before any pass, naming its platform. When none answers, the newest attempt that does
/// not answer governs, so a `broken` or `hung` run shows as such; a `not available` receipt never does. A `fresh`
/// check is never governed by an old run: with no `--max-age` here, its receipt never counts.
pub(crate) fn governing_receipt(
    receipts: &[Receipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Option<Receipt> {
    let stored: Vec<StoredReceipt> = receipts
        .iter()
        .map(|receipt| StoredReceipt { receipt: receipt.clone(), scope: shared_scope(receipt), in_directory: true })
        .collect();
    let build_rules =
        Narrowing { build: narrowing.build.clone(), require_signature: narrowing.require_signature, ..Default::default() };
    let standing = standing_for_key(&stored, key, rules, &build_rules);
    standing.receipt.filter(|_| standing.counts).map(|stood| stood.receipt)
}
