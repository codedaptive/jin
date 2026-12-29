use crate::kept_listings::kept_listings;
use crate::notes_for::notes_for;
use cjin_store::Store;

pub(crate) fn carried_fields(store: &dyn Store, source: &str, readable: bool) -> Result<Option<(String, String)>, String> {
    Ok(notes_for(&kept_listings(store)?, source).next().filter(|note| note.why.is_empty()).and_then(|note| {
        let free = note.free.as_deref()?;
        Some((note.roles.as_ref()?.note_field(), if readable { free } else { cjin_rows::NO_READS }.to_owned()))
    }))
}
