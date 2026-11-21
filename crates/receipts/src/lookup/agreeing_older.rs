use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_among, started_order};

/// The receipts in the directory that an agreeing newer one makes redundant for `key` (spec s7: `tn run` keeps the
/// newer and removes the other when it answers).
///
/// Among the receipts in the directory that count for `key`: none when they dispute (`dispute_among`), so every
/// disputed receipt stays. Otherwise, on each platform, the newest whose verdict answers is kept, and each older
/// one with the same verdict is returned. Platforms in name order, each oldest first.
pub(crate) fn agreeing_older<'a>(candidates: &'a [StoredReceipt], key: &ReceiptKey) -> Vec<&'a StoredReceipt> {
    let counting = || candidates.iter().filter(|stored| stored.in_directory && counts_for_key(stored, key));
    if dispute_among(counting()).is_some() {
        return Vec::new();
    }
    let mut by_platform: BTreeMap<&str, Vec<&StoredReceipt>> = BTreeMap::new();
    for stored in counting().filter(|stored| verdict_answers(stored.receipt.outcome.verdict)) {
        by_platform.entry(stored.receipt.platform.as_str()).or_default().push(stored);
    }
    let mut older = Vec::new();
    for mut answering in by_platform.into_values() {
        answering.sort_by(|a, b| started_order(a, b));
        // With no dispute, the receipts that answer share one verdict.
        answering.pop();
        older.extend(answering);
    }
    older
}
