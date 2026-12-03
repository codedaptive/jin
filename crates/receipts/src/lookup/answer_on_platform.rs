use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt, Verdict};

use super::{
    counts_for_check, dispute_for_check, missing_platforms, newest_by_platform, started_order, undisputed_failure,
    Answer, CheckAnswer, CheckRules, Dispute,
};

/// What answers the check on `key` under `rules`, asked on `platform` (spec s4, s8, s12).
///
/// Only the receipts `counts_for_check` accepts count: a whole run (scope `Whole` or `NoCheckFile`, no reach member)
/// with this key, never a `not available` one, and, when the check names `platforms`, only from a named platform.
/// On each platform the newest attempt governs: the one that started last (ties: the larger id), so a newer `broken`
/// or `hung` run hides an older pass on that platform. A dispute is within one platform (`dispute_for_check`).
///
/// When the check names no platforms, the answer, in this order: the latest-started newest `failed` on a platform
/// that does not dispute answers, even beside another platform's dispute, and the check is never `proven` beside it;
/// else, when a platform disputes, nothing answers; else the latest-started newest `flaky` answers, since with none
/// failed and one flaky the check is flaky, naming that platform (spec s8); else the latest-started newest `proven`.
///
/// When the check names platforms, only `platform`'s own newest attempt, the one asking, answers, when its verdict
/// answers (`proven`, `failed` or `flaky`) and `platform` does not dispute; another platform's receipt never
/// answers. The check's verdict reads that platform's failure through `standing_for_key` and `whole_check_receipt`,
/// not this answer. So `ccjin run` makes this machine's part when no receipt of this machine's answers (spec s8).
/// `platform` is read only when the check names platforms.
/// `owed` lists the named platforms whose newest attempt is absent or does not answer (`missing_platforms`), so a
/// caller can say which still need a proof.
///
/// `fresh` is not applied here: `ccjin run` drops the answer of a `fresh` check and runs it instead. Where the check
/// stands under every rule, `fresh` included, is `standing_for_key`; the newest receipt that counts, whatever its
/// verdict, is `newest_counting`.
pub fn answer_on_platform(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    platform: &str,
) -> CheckAnswer {
    let newest = newest_by_platform(candidates.iter().filter(|stored| counts_for_check(stored, key, rules)));
    let dispute = dispute_for_check(candidates, key, rules);
    let answer = answering(&newest, dispute.as_ref(), rules, platform)
        .map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory });
    CheckAnswer { answer, owed: missing_platforms(&rules.platforms, &newest) }
}

/// The newest attempt that answers, in the order `answer_on_platform` gives.
fn answering<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    dispute: Option<&Dispute>,
    rules: &CheckRules,
    platform: &str,
) -> Option<&'a StoredReceipt> {
    if !rules.platforms.is_empty() {
        if dispute.is_some_and(|dispute| dispute.receipts.iter().any(|receipt| receipt.platform == platform)) {
            return None;
        }
        return newest.get(platform).copied().filter(|stored| verdict_answers(stored.receipt.outcome.verdict));
    }
    if let Some(failed) = undisputed_failure(newest, dispute) {
        return Some(failed);
    }
    if dispute.is_some() {
        return None;
    }
    let latest = |verdict: Verdict| {
        let with_verdict = newest.values().copied().filter(move |stored| stored.receipt.outcome.verdict == verdict);
        with_verdict.max_by(|a, b| started_order(a, b))
    };
    latest(Verdict::Flaky).or_else(|| latest(Verdict::Proven))
}
