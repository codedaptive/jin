use std::cmp::Ordering;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt, Verdict};

use super::{counts_for_key, dispute_among, narrowing_admits, started_order, Narrowing};

/// The receipts of `platform` in the directory that the newest valid one of `key` on the same platform makes
/// removable: the older ones that prove nothing (spec s7: when a valid signed newest is kept, the older unsigned or
/// mismatched receipts of the same check and platform are removed; another platform's receipt is never deleted).
/// `candidates` are one check's receipts, of every key.
///
/// The kept receipt and the dispute are chosen among the directory receipts of `platform` that count for `key` and are
/// valid, that is whose build signature checks and, for a reach receipt, whose carried base receipt is validly signed
/// (`narrowing_admits` under the default narrowing). When the valid ones whose verdict answers hold both a pass
/// (`proven` or `flaky`) and a `failed` one they dispute (`dispute_among`), and when there is none there is nothing to
/// keep; either way nothing is returned. Otherwise the newest of them is kept, and the result is every directory
/// receipt of the check and platform whose signature does not check, or, for a reach receipt, whose carried base
/// receipt is not validly signed, whatever its key, scope and verdict except `not available` (which never answers),
/// that started before the kept one, oldest first: a reach, `--only` or `--failed` receipt included, since an unsigned
/// one proves nothing. Such a receipt never decides what is kept and has no part in the dispute; one newer than the
/// kept one stays. Valid receipts of any kind and key are never returned, and receipts of other platforms never are.
pub(crate) fn agreeing_older<'a>(
    candidates: &'a [StoredReceipt],
    key: &ReceiptKey,
    platform: &str,
) -> Vec<&'a StoredReceipt> {
    let here = |stored: &&StoredReceipt| stored.in_directory && stored.receipt.platform == platform;
    let valid = |stored: &StoredReceipt| narrowing_admits(&stored.receipt, &Narrowing::default());
    let answering: Vec<&StoredReceipt> = candidates
        .iter()
        .filter(here)
        .filter(|stored| counts_for_key(stored, key))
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
        .filter(here)
        .filter(|stored| {
            stored.receipt.outcome.verdict != Verdict::NotAvailable
                && !valid(stored)
                && started_order(stored, kept) == Ordering::Less
        })
        .collect();
    older.sort_by(|a, b| started_order(a, b));
    older
}
