use std::cmp::Ordering;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_among, narrowing_admits, started_order, Narrowing};

/// The receipts of `platform` in the directory that the newest valid one of the same platform makes removable for
/// `key`: the older ones that prove nothing (spec s7: when a valid signed newest is kept, the older unsigned or
/// mismatched receipts of the same check and platform are removed; another platform's receipt is never deleted).
///
/// A directory receipt made on `platform` that counts for `key` is valid when its build
/// signature checks (`narrowing_admits` under the default narrowing). When the valid ones whose verdict answers hold
/// both a pass (`proven` or `flaky`) and a `failed` one they dispute (`dispute_among`), and when there is none there
/// is nothing to keep; either way nothing is returned. Otherwise the newest of them is kept, and the result is every
/// receipt of the platform and key whose signature does not check, whatever its verdict (`counts_for_key` excludes `not
/// available`), that started before the kept one, oldest first. Such a receipt never decides what is kept and has no
/// part in the dispute; one newer than the kept one stays. Older valid receipts, which agree with the kept one, stay,
/// as receipts under the same key do (spec s7), and a signed receipt whose verdict does not answer is never returned.
/// Receipts of other platforms are never returned.
pub(crate) fn agreeing_older<'a>(
    candidates: &'a [StoredReceipt],
    key: &ReceiptKey,
    platform: &str,
) -> Vec<&'a StoredReceipt> {
    let ours = |stored: &&StoredReceipt| {
        stored.in_directory && stored.receipt.platform == platform && counts_for_key(stored, key)
    };
    let valid = |stored: &StoredReceipt| narrowing_admits(&stored.receipt, &Narrowing::default());
    let answering: Vec<&StoredReceipt> = candidates
        .iter()
        .filter(ours)
        .filter(|stored| verdict_answers(stored.receipt.outcome.verdict) && valid(stored))
        .collect();
    if dispute_among(answering.iter().copied()).is_some() {
        return Vec::new();
    }
    let Some(kept) = answering.into_iter().max_by(|a, b| started_order(a, b)) else {
        return Vec::new();
    };
    let mut older: Vec<&StoredReceipt> = candidates
        .iter()
        .filter(ours)
        .filter(|stored| !valid(stored) && started_order(stored, kept) == Ordering::Less)
        .collect();
    older.sort_by(|a, b| started_order(a, b));
    older
}
