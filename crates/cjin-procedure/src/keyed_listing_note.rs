use crate::carried_fields::carried_fields;
use crate::declaration_free_code::declaration_free_code;
use cjin_cases::FileRoles;
use cjin_discovery::save_listing_note;
use cjin_repo::{FileStates, Repository};
use cjin_runner::RunFault;
use cjin_store::Store;
use std::path::Path;

pub(crate) fn keyed_listing_note(
    store: &(dyn Store + Sync), repo: &dyn Repository, top: &Path, states: &FileStates,
    source: &str, why: Option<&str>, (roles, key): (Option<&FileRoles>, Option<&str>),
) -> Result<(), RunFault> {
    save_listing_note(store, |root| Some(states.code_hash(&[root.to_owned()])), source, why, key, |root| {
        let Some(roles) = roles else { return Ok(carried_fields(store, source, root.is_some())?) };
        let free = match root {
            Some(root) => declaration_free_code(repo, top, states, root, roles)?,
            None => cjin_rows::NO_READS.into(),
        };
        Ok(Some((roles.note_field(), free)))
    })
}
