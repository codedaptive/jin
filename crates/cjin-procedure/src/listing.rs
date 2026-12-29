use crate::carried_fields::carried_fields;
use crate::save_listing_note::save_listing_note;
use cjin_repo::FileStates;
use cjin_store::Store;

pub const LISTING: &str = "listing";

pub fn remember_listing(store: &(dyn Store + Sync), states: &FileStates, source: &str, why: Option<&str>) -> Result<(), String> {
    save_listing_note(store, Some(states), source, why, None, |root| carried_fields(store, source, root.is_some()))
}
