use crate::carried_fields::carried_fields;
use cjin_discovery::{save_listing_note, MissingStore};
use cjin_repo::FileStates;
use cjin_store::Store;

pub fn remember_listing(store: &(dyn Store + Sync), states: &FileStates, source: &str, why: Option<&str>) -> Result<(), String> {
    let missing = MissingStore::new(store);
    save_listing_note(&missing, |root| Some(states.code_hash(&[root.to_owned()])), source, why, None, |root| {
        carried_fields(store, source, root.is_some())
    })?;
    missing.said().map_or(Ok(()), Err)
}
