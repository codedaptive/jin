use crate::key::ReceiptKey;
use crate::lookup::{standing_for_key, CheckRules, Narrowing};
use crate::receipt::{shared_scope, Receipt, StoredReceipt};

/// The receipt that governs `key` among a commit's receipts, under the check's `rules` and only the `build` and
/// `flaky_ok` of `narrowing` (spec s12): its `here`, `max_age_ms`, `now_ms` and `reach_ok` are not read, so no
/// platform, age or reach narrowing applies. A platform whose newest attempt `narrowing_admits` refuses (not validly
/// build-signed, or not of `build` when set) is absent, and its older receipts are not reached. The governing receipt
/// is the one the check stands on (`standing_for_key`) when that counts, else none, so a `flaky` one governs only
/// where flaky counts (`flaky_counts`: the check's `flaky_ok` or the caller's). Each receipt is taken in the
/// directory with the scope its own text gives (`shared_scope`):
/// an only receipt (selection `only` or `only` names) has scope `Only` and never counts (spec s13); a reach receipt
/// (selection `reach` or a reach member) has scope `Reach` and, with no `reach_ok` here, never counts; so neither ever
/// governs, and every other is a whole run.
///
/// So only a platform the check counts takes part; a check naming platforms needs a proof from each, and while one
/// is absent or does not answer, only an attempt that is not a pass can govern. A dispute is within one platform:
/// when one platform holds a pass and a `failed` receipt, none governs, unless a counted platform that does not
/// dispute has a newest attempt that failed: that one governs, naming its platform. Across platforms such a newest
/// `failed` governs before any pass, naming its platform. When none answers, the newest attempt that does not answer
/// governs, so a `broken` or `hung` run shows as such; a `not available` receipt never does, nor a `flaky` one where
/// flaky does not count. A `fresh` check is never governed by an old run: with no `--max-age` here, its receipt
/// never counts.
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
    let build_rules = Narrowing { build: narrowing.build.clone(), flaky_ok: narrowing.flaky_ok, ..Default::default() };
    let standing = standing_for_key(&stored, key, rules, &build_rules);
    standing.receipt.filter(|_| standing.counts).map(|stood| stood.receipt)
}
