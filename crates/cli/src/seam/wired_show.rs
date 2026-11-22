//! wired_show: what `tn show` answers through the receipts crate.
use super::declared_checks::declared_checks;
use super::seam_error_from_git::seam_error_from_git;
use super::stored_test_names::stored_test_names;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use receipts::{DefinitionHash, Narrowing, Store};
use std::path::Path;

/// The receipt `args.target` names in the repository holding `folder`. First by id, in validation/tensile/ (shared)
/// or the store `.tensile/`: any check's receipt, declared or not, with or without a check file. Else, when a
/// declared check has that id, the receipt the receipts crate's `standing_for_key` says stands for the check on the
/// code it covers now. `None` when neither answers, or the id is malformed and no check has it. The answer comes
/// from the index `open_store` has just loaded, so no refresh is needed. The log is read only when asked, through
/// the store, which checks the id's form before it builds any path; the test names only when asked, from the
/// receipt's test list in validation/tensile/, else from the run's results in the store. It starts nothing.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = procio::toplevel(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .tensile/ cannot be opened: {e}")))?;
    let found = match store.receipt(&args.target) {
        Some(stored) => Some(bare(stored.receipt, stored.in_directory, false, false)),
        None => standing_for_check(folder, &store, &args.target)?,
    };
    let Some(mut shown) = found else {
        return Ok(None);
    };
    let receipt = &shown.receipt;
    if args.log {
        shown.log = store
            .log(&receipt.id)
            .map_err(|e| SeamError::Broke(format!("the log of receipt {} cannot be read: {e}", receipt.id)))?;
    }
    if args.tests {
        shown.tests = receipts::read_test_list(&top, &receipt.check.id, &receipt.tests.list).or_else(|| {
            store.results(&receipt.id).and_then(|results| stored_test_names(&results, &receipt.tests.list))
        });
    }
    Ok(Some(shown))
}

/// The receipt standing for the declared check `id` on the code it covers now, marked disputed when the receipts
/// that count disagree; `None` when there is no check file, no check `id`, or no receipt for the code.
fn standing_for_check(folder: &Path, store: &Store, id: &str) -> Result<Option<Shown>, SeamError> {
    let d = match declared_checks(folder) {
        Err(SeamError::NoCheckFile) => return Ok(None),
        other => other?,
    };
    let Some(check) = d.checked.checks.iter().find(|c| c.id == id) else {
        return Ok(None);
    };
    let covered = runners::cover::read_covered_code(check, &d.top)
        .map_err(|why| SeamError::Broke(format!("the code check {id} covers cannot be read: {why}")))?;
    let key = receipts::make_key(&covered.hash, DefinitionHash::Hex(&receipts::check_definition_hash_with(check, &d.files)))
        .map_err(|e| SeamError::Broke(format!("tn cannot make check {id}'s key: {e}")))?;
    let narrowing = Narrowing { here: None, max_age_ms: None, now_ms: receipts::now_ms() };
    let standing =
        receipts::standing_for_key(&store.receipts(id), &key, &receipts::check_rules_of(check), &narrowing);
    let disputed = standing.dispute.is_some();
    Ok(standing.receipt.map(|answer| bare(answer.receipt, answer.in_directory, true, disputed)))
}

/// A found receipt with neither its log nor its test names read yet.
fn bare(receipt: receipts::Receipt, shared: bool, for_check: bool, disputed: bool) -> Shown {
    Shown { receipt, shared, log: None, tests: None, for_check, disputed }
}
