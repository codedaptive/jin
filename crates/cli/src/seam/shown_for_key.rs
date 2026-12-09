//! shown_for_key: the receipt `ccjin show` names for a declared check's key (spec s6, s8).
//! No sibling unit test: it reads the store and asks the check's tools their versions;
//! seam::wired_show_integration (wired_show_tests.rs) covers it, in wired_show_finds_current_receipt_by_check.
use super::Shown;
use receipts::{CheckRules, Here, Narrowing, ReceiptKey, Store, StoredReceipt};
use std::path::Path;

/// What `ccjin show` finds for `check` on `key`, the key of the code it covers now under `top`, among its receipts in
/// `store` validly signed by the build that made them, any build, matched to this machine's platform and the versions
/// of the tools the check uses (`runners::tool_versions`, which asks each tool), or under `anywhere` to any platform
/// and tools. A `fresh` check first: its newest receipt's record and age, with the dispute and its tests when its
/// shared receipts disagree (`fresh_record`), which answers nothing. Else the receipt the whole check stands on
/// (`whole_check_receipt`: a failure on any named platform first, then a flaky one where flaky does not count), else
/// this machine's answer, when its verdict answers (`proven`, `failed` or `flaky`, spec s8) and it is in
/// validation/jin/ (a receipt in the store alone answers nothing, spec s7), with the named platforms still owed a proof
/// and each other named platform's newest receipt. With no answer but a dispute among the receipts that count, the
/// newest disputing receipt, marked disputed: a dispute holds only receipts in validation/jin/, oldest first, so it is
/// shared. With neither, and without `anywhere`: this platform's newest attempt on the code when its verdict answers
/// nothing (`no tests`, `hung`, `broken`; a `not available` one never counts for the key; spec s8: the newest attempt
/// governs), marked not answering; else the newest receipt of the key from any platform and tools
/// (`unmatched_for_key`), marked with what keeps it from answering here. Both carry the owed platforms, the others and
/// whether flaky counts, as every receipt found for the check does. `None` when none of these gives a receipt.
pub(super) fn shown_for_key(
    store: &Store,
    check: &checks::Check,
    top: &Path,
    key: &ReceiptKey,
    anywhere: bool,
) -> Option<Shown> {
    let here =
        (!anywhere).then(|| Here { platform: receipts::current_platform(), tools: runners::tool_versions(check, top) });
    let narrowing = Narrowing { here: here.clone(), now_ms: receipts::now_ms(), ..Narrowing::default() };
    let rules = receipts::check_rules_of(check);
    let all = store.receipts(&check.id);
    let stored = receipts::narrowed_for_platforms(&all, &narrowing, &rules.platforms);
    if rules.fresh {
        return fresh_record(store, &stored, key, &rules);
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
    if let Some(answer) = answer.filter(|a| a.in_directory && receipts::verdict_answers(a.receipt.outcome.verdict)) {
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

/// A fresh check's record on `key`: among the receipts in validation/jin/ (of `stored`, which the caller has
/// narrowed to validly signed ones on this machine's platform and tools, or under `--anywhere` to any), the newest
/// that counts on this code (`receipts::newest_counting`: by start time, whatever its verdict, with platforms named
/// only theirs), with its age now (spec s12). A receipt in this machine's store alone is never named. When those
/// shared receipts disagree (`receipts::dispute_for_check`), the dispute and the tests it is about, read from
/// validation/jin/ under the store's root and the skipped names through `store` (`Store::disputed_tests_in_folder`;
/// spec s9: a disagreement is a verdict). `None` when no shared receipt counts.
fn fresh_record(store: &Store, stored: &[StoredReceipt], key: &ReceiptKey, rules: &CheckRules) -> Option<Shown> {
    let shared: Vec<StoredReceipt> = stored.iter().filter(|s| s.in_directory).cloned().collect();
    let newest = receipts::newest_counting(&shared, key, rules)?;
    let dispute = receipts::dispute_for_check(&shared, key, rules);
    Some(Shown {
        for_check: true,
        fresh_age_ms: Some(receipts::now_ms().saturating_sub(newest.receipt.time.started_ms)),
        disputed_tests: dispute.as_ref().map(|d| store.disputed_tests_in_folder(d)).unwrap_or_default(),
        dispute,
        receipt: newest.receipt,
        ..Shown::default()
    })
}
