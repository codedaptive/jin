//! standing_for_check: what `ccjin show` finds for a declared check on the code it covers now (spec s6, s8).
//! No sibling unit test: it reads git and the store; seam::wired_show_integration (wired_show_tests.rs) covers it,
//! in wired_show_finds_current_receipt_by_check, wired_show_check_refuses_check_file_problems and
//! wired_show_unknown_check_without_and_with_check_file.
use super::declared_checks::declared_checks;
use super::not_receipts_of::not_receipts_of;
use super::problem_from_checks::problem_from_checks;
use super::read_unless_jj_missing::read_unless_jj_missing;
use super::refuse_problems::refuse_problems;
use super::shown_for_key::shown_for_key;
use super::{SeamError, Shown};
use crate::args::ShowArgs;
use crate::proof::problem_from_refused;
use receipts::{DefinitionHash, Store};
use std::path::Path;

/// What `ccjin show` finds for the declared check `args.target` on the code it covers now: the check's key, made as
/// `ccjin run` makes it from the folder read and the check files, answered by `shown_for_key`. `None` when there is no
/// check file, no check of that id, or `shown_for_key` finds no receipt. Any problem in the check files is
/// `SeamError::Problems` (exit 2, spec s9) before any check is looked for. Once the check is found, files the store's
/// index holds as not receipts in its folder under validation/jin/ (`not_receipts_of`) are `SeamError::NotReceipts`,
/// naming each (exit 6, spec s6, s7), before the folder is read. A folder or covered code that cannot be read
/// (`runners::read_folder_typed`, `runners::covered_hash_in`) is not an answer but an error: a folder read stopped by a
/// missing jj is `SeamError::NotAvailable` jj (`read_unless_jj_missing`, exit 3); else `SeamError::Broke` ("the code
/// check <id> covers cannot be read: ..."), which `ccjin show` exits 5 on; so is a key that cannot be made.
pub(super) fn standing_for_check(folder: &Path, store: &Store, args: &ShowArgs) -> Result<Option<Shown>, SeamError> {
    let id = &args.target;
    let d = match declared_checks(folder) {
        Err(SeamError::NoCheckFile { .. }) => return Ok(None),
        other => other?,
    };
    refuse_problems(&d.checked)?;
    let Some(check) = d.checked.checks.iter().find(|c| &c.id == id) else {
        return Ok(None);
    };
    let refused = store.refused_files();
    let not_receipts = not_receipts_of(&refused, id);
    if !not_receipts.is_empty() {
        let named = |e| problem_from_checks(&problem_from_refused(&d.top, e));
        return Err(SeamError::NotReceipts(not_receipts.into_iter().map(named).collect()));
    }
    let cannot_read = |why: String| SeamError::Broke(format!("the code check {id} covers cannot be read: {why}"));
    let folder_read = read_unless_jj_missing(&d.top, runners::read_folder_typed)?.map_err(cannot_read)?;
    let hash = runners::covered_hash_in(&folder_read, check).map_err(cannot_read)?;
    let key = receipts::make_key(
        &hash,
        DefinitionHash::Hex(&receipts::check_definition_hash_with_index(check, &checks::CheckIndex::new(&d.files))),
    )
    .map_err(|e| SeamError::Broke(format!("ccjin cannot make check {id}'s key: {e}")))?;
    Ok(shown_for_key(store, check, &d.top, &key, args.anywhere))
}
