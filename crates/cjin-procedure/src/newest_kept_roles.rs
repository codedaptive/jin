use crate::kept_listings::kept_listings;
use crate::notes_for::notes_for;
use cjin_cases::FileRoles;
use cjin_store::Store;

pub fn newest_kept_roles(store: &dyn Store, source: &str) -> Result<Option<FileRoles>, String> {
    Ok(notes_for(&kept_listings(store)?, source).next()
        .filter(|note| note.why.is_empty()).and_then(|note| note.roles.clone()))
}
