use crate::key::ReceiptKey;
use crate::lookup::{answer_for_key, dispute_for_key};
use crate::receipt::{key_of, Receipt, RunScope, StoredReceipt, Verdict};

/// The receipt that governs `key` among a commit's receipts (spec s12). Each is taken as a whole run: milestone 1
/// writes no other kind to the shared directory (`selection` is always `all`). When the receipts with this key are
/// disputed (`dispute_for_key`: a `proven` and a `failed`, on one platform or across platforms, spec s8), none
/// governs: neither half of the pair proves anything. Else the one that answers the key, as `answer_for_key`
/// chooses, governs; when none answers, the newest receipt with this key (by start time, then id) governs, so a
/// `broken` or `hung` run shows as such; a `not available` receipt never does.
pub(crate) fn governing_receipt(receipts: &[Receipt], key: &ReceiptKey) -> Option<Receipt> {
    let stored: Vec<StoredReceipt> = receipts
        .iter()
        .map(|receipt| StoredReceipt { receipt: receipt.clone(), scope: RunScope::Whole, in_directory: true })
        .collect();
    if dispute_for_key(&stored, key).is_some() {
        return None;
    }
    if let Some(answer) = answer_for_key(&stored, key) {
        return Some(answer.receipt);
    }
    receipts
        .iter()
        .filter(|receipt| receipt.outcome.verdict != Verdict::NotAvailable && key_of(receipt) == *key)
        .max_by(|a, b| (a.time.started_ms, &a.id).cmp(&(b.time.started_ms, &b.id)))
        .cloned()
}
