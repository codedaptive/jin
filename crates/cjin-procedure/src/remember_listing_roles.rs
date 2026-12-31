use crate::remember_listing_note;
use cjin_cases::FileRoles;
use cjin_repo::{FileStates, Repository};
use cjin_runner::RunFault;
use cjin_store::Store;
use std::path::Path;

pub fn remember_listing_roles(
    store: &(dyn Store + Sync), repo: &dyn Repository, top: &Path, states: &FileStates,
    source: &str, why: Option<&str>, roles: &FileRoles,
) -> Result<(), RunFault> {
    remember_listing_note(store, repo, top, states, source, why, Some(roles))
}
