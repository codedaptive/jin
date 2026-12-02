//! wired_show: what `ccjin show` answers through the receipts crate.
use super::declared_checks::declared_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_folder::shared_folder;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use ccvcslib::{GitVcs, Vcs};
use receipts::{CheckAnswer, CheckRules, DefinitionHash, Narrowing, ReceiptKey, Store, StoredReceipt};
use std::path::Path;

/// The receipt `args.target` names in the repository holding `folder`. First by id, in validation/jin/ (shared)
/// or the store `.jin/`: any check's receipt, declared or not, with or without a check file. Else, when a
/// declared check has that id (`standing_for_check`), among the receipts validly signed by any build: for a `fresh`
/// check, its newest receipt in validation/jin/ on the code it covers now, with its age and any dispute there, a
/// record that answers nothing; for any other, the receipt `answer_on_platform` gives on this platform for that code
/// when it is in validation/jin/ (a receipt in the store alone answers nothing, spec s7): what `ccjin run` answers
/// from when that receipt is this build's, except where `ccjin run` runs anyway, a run of this key that never
/// finished. `None` when neither gives a receipt, or the id is malformed and no check has it.
/// A shared receipt carries the folder its file is in (`shared_folder`).
/// The answer comes from the index `open_store` has just loaded, so no refresh is needed. The log is read only when
/// asked, through the store, which checks the id's form before it builds any path; the test names only when asked,
/// from the receipt's test list in validation/jin/, else from the run's results in the store. It starts nothing.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let found = match store.receipt(&args.target) {
        Some(stored) => Some(bare(stored.receipt)),
        None => standing_for_check(folder, &store, &args.target)?,
    };
    let Some(mut shown) = found else {
        return Ok(None);
    };
    shown.folder = shared_folder(&store, &top, &shown.receipt.id);
    let receipt = &shown.receipt;
    if args.log {
        shown.log = store
            .log(&receipt.id)
            .map_err(|e| SeamError::Broke(format!("the log of receipt {} cannot be read: {e}", receipt.id)))?;
    }
    if args.tests {
        shown.tests =
            receipts::read_test_list(&top, &receipt.check.id, &receipt.tests.list).or_else(|| store.test_names(&receipt.id));
    }
    Ok(Some(shown))
}

/// What `ccjin show` finds for the declared check `id` on the code it covers now, among its receipts validly signed by
/// the build that made them, any build (receipts' lookup admits no other: an unsigned one, or one whose signature
/// does not match its build, is dropped with any older receipt of its key and platform it shadows, as for
/// `ccjin status`). A `fresh` check first: its newest receipt's record and age, with the dispute and its tests when
/// its shared receipts disagree (`fresh_record`), which answers nothing. Else the receipt `answer_on_platform` gives
/// when asked on this platform (a counted platform's undisputed failure first, else this platform's proven, or with no
/// platforms named the latest proven) when it is in validation/jin/ (a receipt in the store alone answers nothing,
/// spec s7), with the named platforms still owed a proof. With no answer but a dispute among the receipts that count,
/// the newest disputing receipt, marked disputed: a dispute holds only receipts in validation/jin/, oldest first,
/// so it is shared. `None` when there is no check file, no check `id`, or nothing answers and nothing disputes.
fn standing_for_check(folder: &Path, store: &Store, id: &str) -> Result<Option<Shown>, SeamError> {
    let d = match declared_checks(folder) {
        Err(SeamError::NoCheckFile) => return Ok(None),
        other => other?,
    };
    let Some(check) = d.checked.checks.iter().find(|c| c.id == id) else {
        return Ok(None);
    };
    let hash = runners::read_folder(&d.top)
        .and_then(|f| runners::covered_hash_in(&f, check))
        .map_err(|why| SeamError::Broke(format!("the code check {id} covers cannot be read: {why}")))?;
    let key = receipts::make_key(&hash, DefinitionHash::Hex(&receipts::check_definition_hash_with(check, &d.files)))
        .map_err(|e| SeamError::Broke(format!("ccjin cannot make check {id}'s key: {e}")))?;
    let stored = receipts::narrowed_candidates(&store.receipts(id), &Narrowing::default());
    let rules = receipts::check_rules_of(check);
    if rules.fresh {
        return Ok(fresh_record(store, &stored, &key, &rules));
    }
    let CheckAnswer { answer, owed } = receipts::answer_on_platform(&stored, &key, &rules, &receipts::current_platform());
    if let Some(answer) = answer.filter(|a| a.in_directory) {
        return Ok(Some(Shown { for_check: true, owed, ..bare(answer.receipt) }));
    }
    let newest = receipts::dispute_for_check(&stored, &key, &rules).and_then(|dispute| dispute.receipts.last().cloned());
    Ok(newest.map(|receipt| Shown { for_check: true, disputed: true, owed, ..bare(receipt) }))
}

/// A fresh check's record on `key`: among the receipts in validation/jin/ (of `stored`, which the caller has
/// narrowed to validly signed ones), the newest that counts on this code
/// (`receipts::newest_counting`: by start time, whatever its verdict, with platforms named only theirs), with its age
/// now (spec s12). A receipt in this machine's store alone is never named. When those shared receipts disagree
/// (`receipts::dispute_for_check`), the dispute and the tests it is about, read from validation/jin/ under the
/// store's root and the skipped names through `store` (`Store::disputed_tests_in_folder`; spec s9: a disagreement
/// is a verdict). `None` when no shared receipt counts.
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
        ..bare(newest.receipt)
    })
}

/// A receipt found by its id, with neither its folder, its log nor its test names read yet.
fn bare(receipt: receipts::Receipt) -> Shown {
    Shown {
        receipt,
        folder: None,
        log: None,
        tests: None,
        for_check: false,
        disputed: false,
        owed: Vec::new(),
        fresh_age_ms: None,
        dispute: None,
        disputed_tests: Vec::new(),
    }
}
