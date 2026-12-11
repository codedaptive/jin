//! wired_show: what `ccjin show` answers through the receipts crate.
use super::adhoc_words::adhoc_words;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_folder::shared_folder;
use super::standing_for_check::standing_for_check;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

/// The receipt `args.target` names in the repository holding `folder`. First by id, in validation/jin/ (shared) or the
/// store `.jin/`: any check's receipt, declared or not, with or without a check file. Else, when a declared check has
/// that id, the receipt `standing_for_check` finds for the code it covers now, which may be one that answers nothing
/// here, named with why; its verdict still sets the exit code. When no receipt has that id, any problem in the check
/// files is `SeamError::Problems` (exit 2, spec s9), whatever the id, and a declared check whose folder under
/// validation/jin/ holds files that are not receipts is `SeamError::NotReceipts` (exit 6, spec s6, s7;
/// `standing_for_check`), so a receipt named by its id is never refused for them; otherwise `None` when neither gives a
/// receipt, or the id is malformed and no check has it. A receipt found by its id carries its ad hoc check's command
/// words (`adhoc_words`), empty for a declared check's.
/// A shared receipt carries the folder its file is in (`shared_folder`); a measure's receipt carries its named numbers,
/// read again from its receipt file (`Store::full_receipt`), none when that file does not read back.
/// A receipt the store holds has its covered files read again from its receipt file (`receipts::receipt_files`) for its
/// pins, none when that file does not read back.
/// The answer comes from the index `open_store` has just loaded, so no refresh is needed. The log is read only when
/// asked, through the store, which checks the id's form before it builds any path; the test names only when asked,
/// from the receipt's test list in validation/jin/, else from the run's results in the store. It runs no check; for a
/// check without `--anywhere` it asks the check's tools their versions.
pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = receipts::open_store(&top)
        .map_err(|e| SeamError::Broke(format!("the store .jin/ cannot be opened: {e}")))?;
    let found = match store.receipt(&args.target) {
        Some(stored) => Some(Shown { adhoc: adhoc_words(&stored), receipt: stored.receipt, ..Shown::default() }),
        None => standing_for_check(folder, &store, args)?,
    };
    let Some(mut shown) = found else {
        return Ok(None);
    };
    shown.folder = shared_folder(&store, &top, &shown.receipt.id);
    if let Some(stored) = store.receipt(&shown.receipt.id) {
        let folder = store.receipt_folder(&stored);
        shown.receipt.code.files = receipts::receipt_files(&folder, &shown.receipt.id).unwrap_or_default();
    }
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
