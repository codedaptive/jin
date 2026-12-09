//! wired_show: what `ccjin show` answers through the receipts crate.
use super::absent_listing_failed::absent_listing_failed;
use super::declared_checks::declared_checks;
use super::jj_missing::jj_missing;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_folder::shared_folder;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use ccvcslib::{GitVcs, Vcs};
use receipts::{CheckRules, DefinitionHash, Here, Narrowing, ReceiptKey, Store, StoredReceipt};
use std::path::Path;

/// The receipt `args.target` names in the repository holding `folder`. First by id, in validation/jin/ (shared)
/// or the store `.jin/`: any check's receipt, declared or not, with or without a check file. Else, when a
/// declared check has that id, the receipt `standing_for_check` finds for the code it covers now, which may be one
/// that answers nothing here, named with why; its verdict still sets the exit code. `None` when neither gives a
/// receipt, or the id is malformed and no check has it.
/// A shared receipt carries the folder its file is in (`shared_folder`); a measure's receipt carries its named numbers,
/// read again from its receipt file (`Store::full_receipt`), none when that file does not read back.
/// The answer comes from the index `open_store` has just loaded, so no refresh is needed. The log is read only when
/// asked, through the store, which checks the id's form before it builds any path; the test names only when asked,
/// from the receipt's test list in validation/jin/, else from the run's results in the store. It runs no check; for a
/// check without `--anywhere` it asks the check's tools their versions.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let found = match store.receipt(&args.target) {
        Some(stored) => Some(Shown { receipt: stored.receipt, ..Shown::default() }),
        None => standing_for_check(folder, &store, args)?,
    };
    let Some(mut shown) = found else {
        return Ok(None);
    };
    shown.folder = shared_folder(&store, &top, &shown.receipt.id);
    let receipt = &shown.receipt;
    if receipt.check.kind == "measure" {
        shown.numbers = store.full_receipt(&receipt.id).map(|full| full.numbers).unwrap_or_default();
    }
    if args.log {
        shown.log = store
            .log(&receipt.id)
            .map_err(|e| SeamError::Broke(format!("the log of receipt {} cannot be read: {e}", receipt.id)))?;
    }
    if args.tests {
        shown.tests = receipts::read_test_list(&top, &receipt.check.id, &receipt.tests.list)
            .or_else(|| store.test_names(&receipt.id));
    }
    Ok(Some(shown))
}

/// What `ccjin show` finds for the declared check `args.target` on the code it covers now (spec s6, s8), among its
/// receipts validly signed by the build that made them, any build, matched to this machine's platform and the
/// versions of the tools the check uses (`runners::tool_versions`, which asks each tool), or under `--anywhere` to any
/// platform and tools. A `fresh` check first: its newest receipt's record and age, with the dispute and its tests when
/// its shared receipts disagree (`fresh_record`), which answers nothing. Else the receipt the whole check stands on
/// (`whole_check_receipt`: a failure on any named platform first, then a flaky one where flaky does not count), else
/// this machine's answer, when its verdict answers (`proven`, `failed` or `flaky`, spec s8) and it is in
/// validation/jin/ (a receipt in the store alone answers nothing, spec s7), with
/// the named platforms still owed a proof and each other named platform's newest receipt. With no answer but a dispute
/// among the receipts that count, the newest disputing receipt, marked disputed: a dispute holds only receipts in
/// validation/jin/, oldest first, so it is shared. With neither, and without `--anywhere`: this platform's newest
/// attempt on the code when its verdict answers nothing (`no tests`, `hung`, `broken`; a `not available` one never
/// counts for the key; spec s8: the newest attempt governs), marked not answering; else the newest receipt of the key
/// from any platform and tools (`unmatched_for_key`), marked with what keeps it from answering here. Both carry the
/// owed platforms, the others and whether flaky counts, as every receipt found for the check does. `None` when there
/// is no check file, no check of that id, or none of these gives a receipt. A folder or covered code that cannot be
/// read (`runners::read_folder`, `runners::covered_hash_in`) is not an answer but an error: a folder read that failed
/// at listing the absent paths (`absent_listing_failed`) in a jj folder whose jj is missing (`jj_missing`) is
/// `SeamError::NotAvailable` jj (exit 3, spec s9); else `SeamError::Broke` ("the code check <id> covers cannot be
/// read: ..."), which `ccjin show` exits 5 on; so is a key that cannot be made.
fn standing_for_check(folder: &Path, store: &Store, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let id = &args.target;
    let d = match declared_checks(folder) {
        Err(SeamError::NoCheckFile) => return Ok(None),
        other => other?,
    };
    let Some(check) = d.checked.checks.iter().find(|c| &c.id == id) else {
        return Ok(None);
    };
    let cannot_read = |why: String| SeamError::Broke(format!("the code check {id} covers cannot be read: {why}"));
    let jj_stops = |why: &str| absent_listing_failed(why) && jj_missing(&d.top);
    let folder_read = runners::read_folder(&d.top).map_err(|why| {
        if jj_stops(&why) { SeamError::NotAvailable { tool: "jj".into() } } else { cannot_read(why) }
    })?;
    let hash = runners::covered_hash_in(&folder_read, check).map_err(cannot_read)?;
    let key = receipts::make_key(
        &hash,
        DefinitionHash::Hex(&receipts::check_definition_hash_with_index(check, &checks::CheckIndex::new(&d.files))),
    )
    .map_err(|e| SeamError::Broke(format!("ccjin cannot make check {id}'s key: {e}")))?;
    let here = (!args.anywhere)
        .then(|| Here { platform: receipts::current_platform(), tools: runners::tool_versions(check, &d.top) });
    let narrowing = Narrowing { here: here.clone(), now_ms: receipts::now_ms(), ..Narrowing::default() };
    let rules = receipts::check_rules_of(check);
    let all = store.receipts(id);
    let stored = receipts::narrowed_for_platforms(&all, &narrowing, &rules.platforms);
    if rules.fresh {
        return Ok(fresh_record(store, &stored, &key, &rules));
    }
    let standing = receipts::standing_for_key(&stored, &key, &rules, &narrowing);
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
        return Ok(Some(found(answer.receipt.clone())));
    }
    if let Some(newest) = receipts::dispute_for_check(&stored, &key, &rules).and_then(|d| d.receipts.last().cloned()) {
        return Ok(Some(Shown { disputed: true, ..found(newest) }));
    }
    let Some(here) = here else {
        return Ok(None);
    };
    if let Some(own) = standing.receipt.as_ref().filter(|a| !receipts::verdict_answers(a.receipt.outcome.verdict)) {
        return Ok(Some(Shown { not_answering: true, ..found(own.receipt.clone()) }));
    }
    let anywhere = receipts::narrowed_candidates(&all, &Narrowing::default());
    Ok(receipts::unmatched_for_key(&anywhere, &key, &here)
        .map(|(answer, mismatch)| Shown { unmatched: Some(mismatch), ..found(answer.receipt) }))
}

/// A fresh check's record on `key`: among the receipts in validation/jin/ (of `stored`, which the caller has
/// narrowed to validly signed ones on this machine's platform and tools, or under `--anywhere` to any), the newest
/// that counts on this code (`receipts::newest_counting`: by start time, whatever its verdict, with platforms named
/// only theirs), with its age now (spec s12). A receipt in this machine's store alone is never named. When those
/// shared receipts disagree (`receipts::dispute_for_check`), the dispute and the tests it is about, read from
/// validation/jin/ under the store's root and the skipped names through `store` (`Store::disputed_tests_in_folder`;
/// spec s9: a disagreement is a verdict). `None` when no shared receipt counts.
fn fresh_record(
    store: &Store,
    stored: &[StoredReceipt],
    key: &ReceiptKey,
    rules: &CheckRules,
) -> Option<Shown> {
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
