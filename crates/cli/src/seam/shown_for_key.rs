use super::Shown;
use receipts::{CheckRules, Here, Narrowing, ReceiptKey, Store, StoredReceipt};
use std::path::Path;

pub(super) fn shown_for_key(
    store: &Store,
    check: &checks::Check,
    top: &Path,
    key: &ReceiptKey,
    anywhere: bool,
    store_stands: bool,
) -> Option<Shown> {
    let here =
        (!anywhere).then(|| Here { platform: receipts::current_platform(), tools: runners::tool_versions(check, top) });
    let narrowing = Narrowing { here: here.clone(), now_ms: receipts::now_ms(), ..Narrowing::default() };
    let rules = receipts::check_rules_of(check);
    let all = store.receipts(&check.id);
    let stored = receipts::narrowed_for_platforms(&all, &narrowing, &rules.platforms);
    if rules.fresh {
        return fresh_record(store, &stored, key, &rules, store_stands);
    }
    let standing = receipts::standing_for_key(&stored, key, &rules, &narrowing);
    let found = |receipt| Shown {
        receipt,
        for_check: true,
        owed: standing.missing_platforms.clone(),
        others: standing.others.clone(),
        flaky_counts: receipts::flaky_counts(&rules, &narrowing),
        ..Shown::default()
    };
    let answer = receipts::whole_check_receipt(&standing, &rules, &narrowing).or(standing.answer.as_ref());
    if let Some(answer) = answer.filter(|a| (a.in_directory || store_stands) && receipts::verdict_answers(a.receipt.outcome.verdict)) {
        return Some(found(answer.receipt.clone()));
    }
    if let Some(newest) = receipts::dispute_for_check(&stored, key, &rules).and_then(|d| d.receipts.last().cloned()) {
        return Some(Shown { disputed: true, ..found(newest) });
    }
    let here = here?;
    if let Some(own) = standing.receipt.as_ref().filter(|a| !receipts::verdict_answers(a.receipt.outcome.verdict)) {
        return Some(Shown { not_answering: true, ..found(own.receipt.clone()) });
    }
    let candidates = receipts::narrowed_candidates(&all, &Narrowing::default());
    receipts::unmatched_for_key(&candidates, key, &here)
        .map(|(answer, mismatch)| Shown { unmatched: Some(mismatch), ..found(answer.receipt) })
}

fn fresh_record(store: &Store, stored: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules, store_stands: bool) -> Option<Shown> {
    let eligible: Vec<StoredReceipt> = stored.iter().filter(|s| s.in_directory || store_stands).cloned().collect();
    let newest = receipts::newest_counting(&eligible, key, rules)?;
    let dispute = receipts::dispute_for_check(&eligible, key, rules);
    Some(Shown {
        for_check: true,
        fresh_age_ms: Some(receipts::now_ms().saturating_sub(newest.receipt.time.started_ms)),
        disputed_tests: dispute.as_ref().map(|d| store.disputed_tests_in_folder(d)).unwrap_or_default(),
        dispute,
        receipt: newest.receipt,
        ..Shown::default()
    })
}
