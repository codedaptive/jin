use super::adhoc_words::adhoc_words;
use super::open_store_at::open_store_at;
use super::seam_error_from_git::seam_error_from_git;
use super::shared_folder::shared_folder;
use super::standing_for_check::standing_for_check;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use crate::report::log_unreadable;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

pub(crate) fn wired_show(folder: &Path, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let top = GitVcs::default().working_copy_root(folder).map_err(|e| seam_error_from_git(&e))?;
    let store = open_store_at(&top)?;
    let found = match store.receipt(&args.target) {
        Some(stored) => Some(Shown { adhoc: adhoc_words(&stored), receipt: stored.receipt, ..Shown::default() }),
        None => standing_for_check(folder, &store, args)?,
    };
    let Some(mut shown) = found else {
        return Ok(None);
    };
    shown.folder = shared_folder(&store, &top, &shown.receipt.id);
    if store.receipt(&shown.receipt.id).is_some() {
        let definition = &shown.receipt.check.definition;
        let rules = receipts::CoverRules {
            ignore: serde_json::from_value(definition["ignore"].clone()).unwrap_or_default(),
            also: serde_json::from_value(definition["also"].clone()).unwrap_or_default(),
        };
        shown.receipt.code.files = store.covered_files(&shown.receipt, None, &rules).unwrap_or_default();
    }
    let receipt = &shown.receipt;
    if receipt.check.kind == "measure" {
        shown.numbers = store.full_receipt(&receipt.id).map(|full| full.numbers).unwrap_or_default();
    }
    if args.log {
        shown.log = store.log(&receipt.id).map_err(|e| SeamError::Broke(log_unreadable(&receipt.id, &e)))?;
    }
    if args.tests {
        shown.tests = receipts::read_test_list(&top, &receipt.check.id, &receipt.tests.list)
            .or_else(|| store.test_names(&receipt.id));
    }
    Ok(Some(shown))
}
