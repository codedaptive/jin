use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt};

use super::{counts_for_key, dispute_for_key, newest_by_platform, started_order, Answer};

/// The receipt that answers `key`, if one does (spec s8).
///
/// Only receipts of a whole run (scope `Whole` or `NoCheckFile`) with this key count, and never a `not available`
/// one. On each platform the newest attempt governs: the one that started last (ties: the larger id). It answers
/// only if its verdict is `proven` or `failed`, so a newer `broken` or `hung` run hides an older pass on that
/// platform. Among the platforms that answer, the one that started last wins. Receipts that disagree answer
/// nothing, on one platform or across platforms: when the key is disputed (`dispute_for_key`) there is no answer.
pub fn answer_for_key(candidates: &[StoredReceipt], key: &ReceiptKey) -> Option<Answer> {
    if dispute_for_key(candidates, key).is_some() {
        return None;
    }
    newest_by_platform(candidates.iter().filter(|stored| counts_for_key(stored, key)))
        .into_values()
        .filter(|stored| verdict_answers(stored.receipt.outcome.verdict))
        .max_by(|a, b| started_order(a, b))
        .map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory })
}
