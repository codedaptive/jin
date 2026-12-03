use std::cmp::Ordering;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_among, narrowing_admits, started_order, Narrowing};

/// The receipts of `platform` in the directory that the newest valid one of the same platform makes redundant for
/// `key` (spec s7: a whole run replaces only its own platform's receipt; another platform's receipt is never
/// deleted).
///
/// A directory receipt made on `platform` that counts for `key` is valid when its verdict answers and its build
/// signature checks (`narrowing_admits` under the default narrowing). When the valid ones hold both a pass (`proven`
/// or `flaky`) and a `failed` one they dispute (`dispute_among`), and when there is no valid one there is nothing to
/// keep; either way nothing is returned, receipts whose signature does not check included. Otherwise the newest valid
/// one is kept, and the result is every older valid one, which agrees with it (both pass, or both `failed`), together
/// with every receipt of the platform and key whose signature does not check (`narrowing_admits`), whatever its
/// verdict (`counts_for_key` excludes `not available`), that started before the kept one, oldest first. Such a receipt
/// never decides what is kept and has no part in the dispute; one newer than the kept one stays. A signed receipt
/// whose verdict does not answer is never returned. Receipts of other platforms are never returned.
pub(crate) fn agreeing_older<'a>(
    candidates: &'a [StoredReceipt],
    key: &ReceiptKey,
    platform: &str,
) -> Vec<&'a StoredReceipt> {
    let ours = |stored: &&StoredReceipt| {
        stored.in_directory && stored.receipt.platform == platform && counts_for_key(stored, key)
    };
    let valid = |stored: &StoredReceipt| narrowing_admits(&stored.receipt, &Narrowing::default());
    let mut answering: Vec<&StoredReceipt> = candidates
        .iter()
        .filter(ours)
        .filter(|stored| verdict_answers(stored.receipt.outcome.verdict) && valid(stored))
        .collect();
    if dispute_among(answering.iter().copied()).is_some() {
        return Vec::new();
    }
    answering.sort_by(|a, b| started_order(a, b));
    let Some(kept) = answering.pop() else {
        return Vec::new();
    };
    answering.extend(
        candidates
            .iter()
            .filter(ours)
            .filter(|stored| !valid(stored) && started_order(stored, kept) == Ordering::Less),
    );
    answering.sort_by(|a, b| started_order(a, b));
    answering
}
