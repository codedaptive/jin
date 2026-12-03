use crate::key::ReceiptKey;
use crate::receipt::{key_of, verdict_answers, RunScope, StoredReceipt, Verdict};

use super::{started_order, Answer, CheckRules};

/// What answers a later `ccjin run --reach <base>` of the check on `key` under `rules` (spec s7, s13): only a reach
/// receipt counts here, one stored with scope `Reach` that carries a reach member whose `base` is `base`, the
/// resolved commit id, with this key, a verdict other than `not available`, and, when the check names `platforms`,
/// from one of them. A whole run's receipt never answers, nor does a reach member stored under any other scope (a
/// partial or foreign run), nor does a receipt carrying `only` names (spec s6, s7, s13).
///
/// The newest of those (`started_order`) governs: it answers when its verdict answers (`verdict_answers`), so a newer
/// `broken` or `hung` reach run hides an older pass, and a `failed` one answers as a failure.
pub fn reach_answer(candidates: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules, base: &str) -> Option<Answer> {
    candidates
        .iter()
        .filter(|stored| {
            let receipt = &stored.receipt;
            stored.scope == RunScope::Reach
                && receipt.reach.as_ref().is_some_and(|reach| reach.base == base)
                && receipt.outcome.verdict != Verdict::NotAvailable
                && receipt.only.is_none()
                && key_of(receipt) == *key
                && (rules.platforms.is_empty() || rules.platforms.contains(&receipt.platform))
        })
        .max_by(|a, b| started_order(a, b))
        .filter(|newest| verdict_answers(newest.receipt.outcome.verdict))
        .map(|newest| Answer { receipt: newest.receipt.clone(), in_directory: newest.in_directory })
}
