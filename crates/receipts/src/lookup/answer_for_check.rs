use crate::key::ReceiptKey;
use crate::receipt::{StoredReceipt, Verdict};

use super::{counts_for_check, dispute_for_check, newest_by_platform, started_order, Answer, CheckRules};

/// The receipt that answers the check on `key` under `rules`, if one does (spec s4, s8).
///
/// Only the receipts `counts_for_check` accepts count: a whole run (scope `Whole` or `NoCheckFile`) with this key,
/// never a `not available` one, and, when the check names `platforms`, only from a named platform. On each platform
/// the newest attempt governs: the one that started last (ties: the larger id), so a newer `broken` or `hung` run
/// hides an older pass on that platform. Across platforms each platform's newest attempt stands: a `failed` one on
/// any counted platform answers (the latest-started such), and the check is never `proven` beside it; else the
/// latest-started `proven` one answers. A dispute is within one platform: when a platform disputes
/// (`dispute_for_check`), nothing answers.
///
/// It is the receipt that answers a run: it does not ask for a proof from each named platform, nor apply `fresh`.
/// Where the check stands under those rules is `standing_for_key`.
pub fn answer_for_check(candidates: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Answer> {
    if dispute_for_check(candidates, key, rules).is_some() {
        return None;
    }
    let newest = newest_by_platform(candidates.iter().filter(|stored| counts_for_check(stored, key, rules)));
    let latest = |verdict: Verdict| {
        newest.values().filter(|stored| stored.receipt.outcome.verdict == verdict).max_by(|a, b| started_order(a, b))
    };
    latest(Verdict::Failed)
        .or_else(|| latest(Verdict::Proven))
        .map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory })
}
