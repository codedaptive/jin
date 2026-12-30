use crate::keyed_listing_note::keyed_listing_note;
use cjin_cases::FileRoles;
use cjin_discovery::MissingStore;
use cjin_repo::{FileStates, Repository};
use cjin_runner::RunFault;
use cjin_store::Store;
use std::path::Path;

pub fn remember_listing_note(
    store: &(dyn Store + Sync), repo: &dyn Repository, top: &Path, states: &FileStates,
    source: &str, why: Option<&str>, roles: Option<&FileRoles>,
) -> Result<(), RunFault> {
    let missing = MissingStore::new(store);
    keyed_listing_note(&missing, repo, top, states, source, why, (roles, None))?;
    missing.said().map_or(Ok(()), |error| Err(error.into()))
}
