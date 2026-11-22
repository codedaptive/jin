use std::collections::BTreeMap;

use crate::key::ReceiptKey;
use crate::platform::made_here;
use crate::receipt::{verdict_answers, StoredReceipt, Verdict};

use super::{
    counts_for_key, dispute_among, newest_by_platform, started_order, Answer, CheckRules, Narrowing, Standing,
};

/// Where the check stands on `key`, under the check's `rules` and the caller's `narrowing` (spec s8, s12).
///
/// The receipts that count are those `answer_for_key` counts; under `--here`, only those made on this platform
/// with these tool versions (spec s6); and when the check names `platforms`, only those from a named platform.
/// On each platform the newest attempt governs, whatever its verdict.
///
/// With no platform named, the receipt that stands is the latest-started of the newest attempts that answer, or,
/// when none answers, the latest-started of them all. With platforms named, each needs a proof of its own (spec
/// s12, the commit's answer): a newest attempt that failed stands (the latest such); else, when every named
/// platform's newest attempt answers, the latest proven one stands; else the latest attempt that is not proven
/// (broken, hung, no tests); else none. `missing_platforms` lists the named platforms whose newest attempt is
/// absent or does not answer.
///
/// A `fresh` check is never answered by an old run: its receipt is shown with its age and counts only when the
/// caller's `--max-age` covers that age. The receipt answers when it counts and its verdict answers.
///
/// Receipts that disagree answer nothing (spec s8): when the receipts that count are disputed (`dispute_among`),
/// `dispute` holds them, the receipt that stands is still shown, and it neither counts nor answers.
pub fn standing_for_key(
    candidates: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
    narrowing: &Narrowing,
) -> Standing {
    let narrowed = |stored: &&StoredReceipt| {
        counts_for_key(stored, key)
            && narrowing.here.as_ref().is_none_or(|here| made_here(&stored.receipt, here))
            && (rules.platforms.is_empty() || rules.platforms.contains(&stored.receipt.platform))
    };
    let newest = newest_by_platform(candidates.iter().filter(narrowed));
    let dispute = dispute_among(candidates.iter().filter(narrowed));
    let missing_platforms = missing_platforms(&rules.platforms, &newest);
    let stands = if rules.platforms.is_empty() {
        latest(&newest, verdict_answers).or_else(|| latest(&newest, |_| true))
    } else if let Some(failed) = latest(&newest, |verdict| verdict == Verdict::Failed) {
        Some(failed)
    } else if missing_platforms.is_empty() {
        latest(&newest, |verdict| verdict == Verdict::Proven)
    } else {
        latest(&newest, |verdict| verdict != Verdict::Proven)
    };
    let receipt = stands.map(|stored| Answer { receipt: stored.receipt.clone(), in_directory: stored.in_directory });
    let age_ms = receipt.as_ref().map(|stood| narrowing.now_ms.saturating_sub(stood.receipt.time.started_ms));
    let counts = dispute.is_none()
        && age_ms.is_some_and(|age| !rules.fresh || narrowing.max_age_ms.is_some_and(|most| age <= most));
    let answer = receipt.clone().filter(|stood| counts && verdict_answers(stood.receipt.outcome.verdict));
    Standing { answer, receipt, age_ms, counts, missing_platforms, dispute }
}

/// The latest-started of the newest attempts whose verdict `wanted` accepts.
fn latest<'a>(
    newest: &BTreeMap<&str, &'a StoredReceipt>,
    wanted: impl Fn(Verdict) -> bool,
) -> Option<&'a StoredReceipt> {
    newest.values().copied().filter(|stored| wanted(stored.receipt.outcome.verdict)).max_by(|a, b| started_order(a, b))
}

/// The named platforms, in the order named and each once, whose newest attempt is absent or does not answer.
fn missing_platforms(named: &[String], newest: &BTreeMap<&str, &StoredReceipt>) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for platform in named {
        let answers = newest.get(platform.as_str()).is_some_and(|newest| verdict_answers(newest.receipt.outcome.verdict));
        if !answers && !missing.contains(platform) {
            missing.push(platform.clone());
        }
    }
    missing
}
