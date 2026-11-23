use crate::key::ReceiptKey;
use crate::lookup::{standing_for_key, CheckRules, Narrowing};
use crate::receipt::{Receipt, RunScope, StoredReceipt};

/// The receipt that governs `key` among a commit's receipts, under the check's `rules` and no narrowing by the
/// caller (spec s12): the receipt the check stands on (`standing_for_key`) when that counts, else none. Each receipt
/// is taken as a whole run in the directory: milestone 1 writes no other kind to the shared directory (`selection`
/// is always `all`).
///
/// So only a platform the check counts takes part; a check naming platforms needs a proof from each, and while one
/// is absent or does not answer, only an attempt that is not proven can govern. A dispute is within one platform:
/// when one platform holds a `proven` and a `failed` receipt, none governs, unless a counted platform that does not
/// dispute has a newest attempt that failed: that one governs, naming its platform. Across platforms such a newest
/// `failed` governs before any pass, naming its platform. When none answers, the newest attempt that does
/// not answer governs, so a `broken` or `hung` run shows as such; a `not available` receipt never does. A `fresh`
/// check is never governed by an old run: with no `--max-age` here, its receipt never counts.
pub(crate) fn governing_receipt(receipts: &[Receipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Receipt> {
    let stored: Vec<StoredReceipt> = receipts
        .iter()
        .map(|receipt| StoredReceipt { receipt: receipt.clone(), scope: RunScope::Whole, in_directory: true })
        .collect();
    // The time asked only measures a receipt's age, and an age matters only to a `fresh` check under `--max-age`.
    let unnarrowed = Narrowing { here: None, max_age_ms: None, now_ms: 0 };
    let standing = standing_for_key(&stored, key, rules, &unnarrowed);
    standing.receipt.filter(|_| standing.counts).map(|stood| stood.receipt)
}
