use crate::carried_fields::carried_fields;
use cjin_discovery::{save_listing_note, MissingStore};
use cjin_repo::FileStates;
use cjin_store::Store;

pub fn remember_listing(store: &(dyn Store + Sync), states: &FileStates, source: &str, why: Option<&str>) -> Result<(), String> {
    save_listing_note(&MissingStore::new(store), |root| Some(states.code_hash(&[root.to_owned()])), source, why, None, |root| {
        carried_fields(store, source, root.is_some())
    })
}
