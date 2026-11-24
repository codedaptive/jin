use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::platform::made_here;
use crate::receipt::{verdict_answers, StoredReceipt, Verdict};

use super::{
    counts_for_check, dispute_among, missing_platforms, narrowing_admits, newest_by_platform, reach_counts,
    started_order, undisputed_failure, Answer, CheckRules, Narrowing, Standing,
};

/// Where the check stands on `key`, under the check's `rules` and the caller's `narrowing` (spec s8, s12).
///
/// The receipts that count are those `counts_for_check` accepts under `rules` (when the check names `platforms`,
/// only those from a named platform), and under `--reach-ok` (`narrowing.reach_ok`) also each sound reach receipt,
/// counted with the base receipt it carries (`reach_counts`, spec s13). Without `--reach-ok` a reach receipt never
/// counts, and the caller can tell one exists by asking again with `reach_ok`. Under `--here` only those made on this
/// platform with these tool versions count (spec s6). On each platform the newest counted attempt is picked first,
/// whatever its build, signature or verdict, and it governs. Under `require_signature` or `build`, when
/// `narrowing_admits` refuses it that platform has no attempt (absent, so the check runs), and no older receipt on it
/// is reached (spec s7, the newest attempt stands).
///
/// Across platforms each platform's newest attempt stands on its own. A newest attempt that failed on a counted
/// platform that does not dispute stands first (`undisputed_failure`, the latest such), so the check is never
/// `proven` beside it, with platforms named or not; else the latest newest attempt that failed on any counted
/// platform. Else, when every named platform's newest attempt answers (always so with no platform named), the latest
/// proven one stands; else the latest attempt that is not proven (broken, hung, no tests); else none. With platforms
/// named each needs a proof of its own (spec s12, the commit's answer): `missing_platforms` lists the named
/// platforms whose newest attempt is absent or does not answer.
///
/// A `fresh` check is never answered by an old run: its receipt is shown with its age and counts only when the
/// caller's `--max-age` covers that age. The receipt answers when it counts and its verdict answers.
///
/// A dispute is within one platform (spec s8): when a counted platform holds a `proven` and a `failed` receipt in
/// the directory (`dispute_among`), `dispute` holds them; only receipts no later refused receipt on their platform
/// shadows take part. A failure on a counted platform that does not dispute
/// still stands beside it (a counted platform's failure makes the check failed), and counts and answers when the
/// `fresh` rule above allows; otherwise the receipt that stands is still shown, and it neither counts nor answers.
pub fn standing_for_key(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Standing {
    let counted = candidates.iter().filter(|stored| {
        (counts_for_check(stored, key, rules) || (narrowing.reach_ok && reach_counts(stored, key, rules)))
            && narrowing.here.as_ref().is_none_or(|here| made_here(&stored.receipt, here))
    });
    let visible = unshadowed(counted, narrowing);
    let newest = newest_by_platform(visible.iter().copied());
    let dispute = dispute_among(visible.iter().copied());
    let missing_platforms = missing_platforms(&rules.platforms, &newest);
    let failed_alone = undisputed_failure(&newest, dispute.as_ref());
    let stands = failed_alone
        .or_else(|| latest(&newest, |verdict| verdict == Verdict::Failed))
        .or_else(|| latest(&newest, |verdict| verdict == Verdict::Proven).filter(|_| missing_platforms.is_empty()))
        .or_else(|| latest(&newest, |verdict| verdict != Verdict::Proven));
    let receipt = stands.map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory });
    let age_ms = receipt.as_ref().map(|stood| narrowing.now_ms.saturating_sub(stood.receipt.time.started_ms));
    let counts = (dispute.is_none() || failed_alone.is_some())
        && age_ms.is_some_and(|age| !rules.fresh || narrowing.max_age_ms.is_some_and(|most| age <= most));
    let answer = receipt.clone().filter(|stood| counts && verdict_answers(stood.receipt.outcome.verdict));
    Standing { answer, receipt, age_ms, counts, missing_platforms, dispute }
}

/// The `counted` receipts `narrowing_admits` accepts and that no later-started refused receipt on the same platform
/// shadows, so a refused newest attempt hides every older one on its platform. Each receipt is judged once, since
/// judging may verify a signature. With both build rules off every receipt is admitted and all are kept.
fn unshadowed<'a>(
    counted: impl Iterator<Item = &'a StoredReceipt>,
    narrowing: &Narrowing,
) -> Vec<&'a StoredReceipt> {
    let judged: Vec<(&StoredReceipt, bool)> =
        counted.map(|stored| (stored, narrowing_admits(&stored.receipt, narrowing))).collect();
    let shadowed = |stored: &StoredReceipt| {
        judged.iter().any(|(later, admitted)| {
            !admitted
                && later.receipt.platform == stored.receipt.platform
                && started_order(later, stored) == Ordering::Greater
        })
    };
    judged.iter().filter(|(stored, admitted)| *admitted && !shadowed(stored)).map(|(stored, _)| *stored).collect()
}

/// The latest-started of the newest attempts whose verdict `wanted` accepts.
fn latest<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    wanted: impl Fn(Verdict) -> bool,
) -> Option<&'a StoredReceipt> {
    newest.values().copied().filter(|stored| wanted(stored.receipt.outcome.verdict)).max_by(|a, b| started_order(a, b))
}
