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
    let index = checks::CheckIndex::new(&d.files);
    let store_stands = crate::proof::store_stands(&index);
    let key = receipts::make_key(
        &hash,
        DefinitionHash::Hex(&receipts::check_definition_hash_with_index(check, &index)),
    )
    .map_err(|e| SeamError::Broke(format!("ccjin cannot make check {id}'s key: {e}")))?;
    Ok(shown_for_key(store, check, &d.top, &key, args.anywhere, store_stands))
}
