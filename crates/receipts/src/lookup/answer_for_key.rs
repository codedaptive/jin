use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, Answer};

/// The receipt that answers `key`, if one does (spec s8).
///
/// Only receipts of a whole run (scope `Whole` or `NoCheckFile`) with this key count, and never a `not available`
/// one. On each platform the newest attempt governs: the one that started last (ties: the larger id). It answers
/// only if its verdict is `proven` or `failed`, so a newer `broken` or `hung` run hides an older pass on that
/// platform. Among the platforms that answer, the one that started last wins.
pub fn answer_for_key(candidates: &[StoredReceipt], key: &ReceiptKey) -> Option<Answer> {
    let mut newest: BTreeMap<&str, &StoredReceipt> = BTreeMap::new();
    for stored in candidates.iter().filter(|stored| counts_for_key(stored, key)) {
        let held = newest.entry(stored.receipt.platform.as_str()).or_insert(stored);
        if started_order(stored, held) == Ordering::Greater {
            *held = stored;
        }
    }
    newest
        .into_values()
        .filter(|stored| verdict_answers(stored.receipt.outcome.verdict))
        .max_by(|a, b| started_order(a, b))
        .map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory })
}

/// Which started later, by start time and then by id.
fn started_order(a: &StoredReceipt, b: &StoredReceipt) -> Ordering {
    (a.receipt.time.started_ms, &a.receipt.id).cmp(&(b.receipt.time.started_ms, &b.receipt.id))
}
