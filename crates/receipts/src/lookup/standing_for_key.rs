use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::receipt::{verdict_answers, StoredReceipt, Verdict};

use super::{
    admits_where_made, counts_for_check, dispute_among, flaky_counts, missing_platforms, newest_by_platform,
    on_here_platform, reach_counts, started_order, undisputed_failure, Answer, CheckRules, Dispute, Narrowing, Standing,
};

/// Where the check stands on `key`, under the check's `rules` and the caller's `narrowing` (spec s8, s12).
///
/// The receipts that count are those `counts_for_check` accepts under `rules` (with `platforms` named, only those
/// from a named platform), and under `--reach-ok` (`narrowing.reach_ok`) also each sound reach receipt, counted with
/// the base receipt it carries (`reach_counts`, spec s13); without it a reach receipt never counts. Under `here`
/// (`on_here_platform`, spec s8) this platform's receipts take part, matched against this machine's tools, and each
/// other named platform by its newest receipt as recorded; without `here`, every counted platform. On each platform
/// the newest counted attempt governs, whatever its verdict. When `admits_where_made` refuses it, that platform has
/// no attempt (the check runs) and no older receipt on it is reached (spec s7, s8).
///
/// Without `here` each platform's newest attempt stands on its own (spec s8). First a newest `failed` on a counted
/// platform that does not dispute (`undisputed_failure`), else the latest newest `failed`, so the check is never
/// `proven` beside a failure; else the latest newest `flaky`, so the check is flaky naming that platform, except that
/// a flaky that counts (`flaky_counts`) is a proof and, like a `proven`, stands only when no named platform is owed;
/// else the latest `proven` when none is owed; else the latest attempt neither proven nor flaky (broken, hung, no
/// tests); else none. `missing_platforms` lists the named platforms whose newest attempt is absent or does not answer.
///
/// Under `here` the receipt that stands is this platform's newest attempt, unsettled when a dispute holds a receipt
/// of this platform; `others` holds the newest attempt of each other named platform, in the order named. The whole
/// check's receipt is `whole_check_receipt`'s.
///
/// The receipt is live when it is settled and, for a `fresh` check, the caller's `--max-age` covers its age. It
/// answers when live and its verdict answers (`proven`, `failed`, `flaky`); it counts when live, and when `flaky` only
/// where flaky counts for the check, so a flaky receipt that does not count still answers (exit 7, spec s9, s11).
///
/// A dispute is within one platform (`dispute_among`): a counted platform holding a pass (`proven` or `flaky`) and a `failed` receipt.
/// Only receipts no later refused receipt on their platform shadows take part. A receipt a newer one of its key and
/// platform names in `replaces` is not among the candidates the sources (`Store::receipts`, the commit read) give:
/// they drop it. Without `here`, a failure on another counted platform still stands, settled, beside a dispute; otherwise the
/// receipt that stands is unsettled.
pub fn standing_for_key(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Standing {
    let flaky = flaky_counts(rules, narrowing);
    let counted = candidates.iter().filter(|stored| {
        (counts_for_check(stored, key, rules) || (narrowing.reach_ok && reach_counts(stored, key, rules, flaky)))
            && on_here_platform(&stored.receipt, narrowing, &rules.platforms)
    });
    let visible = unshadowed(counted, narrowing);
    let newest = newest_by_platform(visible.iter().copied());
    let dispute = dispute_among(visible.iter().copied());
    let missing_platforms = missing_platforms(&rules.platforms, &newest);
    let (stands, settled, others) = match &narrowing.here {
        Some(here) => on_this_platform(&newest, dispute.as_ref(), &rules.platforms, &here.platform),
        None => across_platforms(&newest, dispute.as_ref(), &missing_platforms, flaky),
    };
    let receipt = stands.map(answer_of);
    let age_ms = receipt.as_ref().map(|stood| narrowing.now_ms.saturating_sub(stood.receipt.time.started_ms));
    let live =
        settled && age_ms.is_some_and(|age| !rules.fresh || narrowing.max_age_ms.is_some_and(|most| age <= most));
    let verdict = receipt.as_ref().map(|stood| stood.receipt.outcome.verdict);
    let counts = live && (verdict != Some(Verdict::Flaky) || flaky);
    let answer = receipt.clone().filter(|_| live && verdict.is_some_and(verdict_answers));
    Standing { answer, receipt, age_ms, counts, missing_platforms, others, dispute }
}

/// The receipt that stands, whether no dispute unsettles it, and the other platforms' newest attempts, all as
/// `standing_for_key` reads them.
type Stood<'a> = (Option<&'a StoredReceipt>, bool, Vec<Answer>);

/// Without `here`: the receipt that stands across every counted platform, `flaky` saying whether a flaky verdict
/// counts; settled when nothing disputes or a failure on a platform that does not dispute stands.
fn across_platforms<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    dispute: Option<&Dispute>,
    missing_platforms: &[String],
    flaky: bool,
) -> Stood<'a> {
    let failed_alone = undisputed_failure(newest, dispute);
    let none_owed = missing_platforms.is_empty();
    let stands = failed_alone
        .or_else(|| latest(newest, |verdict| verdict == Verdict::Failed))
        .or_else(|| latest(newest, |verdict| verdict == Verdict::Flaky).filter(|_| !flaky || none_owed))
        .or_else(|| latest(newest, |verdict| verdict == Verdict::Proven).filter(|_| none_owed))
        .or_else(|| latest(newest, |verdict| !matches!(verdict, Verdict::Proven | Verdict::Flaky)));
    (stands, dispute.is_none() || failed_alone.is_some(), Vec::new())
}

/// Under `here`: this platform's newest attempt, settled when no dispute holds a receipt of this platform, and the
/// newest attempt of each other platform `named`, in the order named and each once.
fn on_this_platform<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    dispute: Option<&Dispute>,
    named: &[String],
    platform: &str,
) -> Stood<'a> {
    let disputed = dispute.is_some_and(|dispute| dispute.receipts.iter().any(|receipt| receipt.platform == platform));
    let others = named
        .iter()
        .enumerate()
        .filter(|(at, name)| name.as_str() != platform && !named[..*at].contains(name))
        .filter_map(|(_, name)| newest.get(name.as_str()).copied().map(answer_of))
        .collect();
    (newest.get(platform).copied(), !disputed, others)
}

/// `stored` as the answer it gives.
fn answer_of(stored: &StoredReceipt) -> Answer {
    Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory }
}

/// The `counted` receipts `admits_where_made` accepts and that no later-started refused receipt on the same platform
/// shadows, so a refused newest attempt hides every older one on its platform. Each receipt is judged once, since
/// judging may verify a signature.
fn unshadowed<'a>(
    counted: impl Iterator<Item = &'a StoredReceipt>,
    narrowing: &Narrowing,
) -> Vec<&'a StoredReceipt> {
    let judged: Vec<(&StoredReceipt, bool)> =
        counted.map(|stored| (stored, admits_where_made(&stored.receipt, narrowing))).collect();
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
