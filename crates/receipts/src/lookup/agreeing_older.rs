use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_among, started_order};

/// The receipts in the directory that an agreeing newer one makes redundant for `key` (spec s7: `tn run` keeps the
/// newer and removes the other when it answers).
///
/// Among the receipts in the directory that count for `key`, each platform is taken on its own, since a dispute is
/// within one platform: a platform whose receipts that answer hold both a `proven` and a `failed` one disputes
/// (`dispute_among`) and keeps them all. On every other platform the newest receipt whose verdict answers is kept,
/// and each older one that answers, which shares its verdict, is returned. Platforms in name order, each oldest
/// first.
pub(crate) fn agreeing_older<'a>(candidates: &'a [StoredReceipt], key: &ReceiptKey) -> Vec<&'a StoredReceipt> {
    let mut by_platform: BTreeMap<&str, Vec<&StoredReceipt>> = BTreeMap::new();
    for stored in candidates.iter().filter(|stored| {
        stored.in_directory && counts_for_key(stored, key) && verdict_answers(stored.receipt.outcome.verdict)
    }) {
        by_platform.entry(stored.receipt.platform.as_str()).or_default().push(stored);
    }
    let mut older = Vec::new();
    for mut answering in by_platform.into_values() {
        if dispute_among(answering.iter().copied()).is_some() {
            continue;
        }
        answering.sort_by(|a, b| started_order(a, b));
        answering.pop();
        older.extend(answering);
    }
    older
}
