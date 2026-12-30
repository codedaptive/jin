use super::{inventories::stored_listings, read_links::read_links, usable_sets::usable_sets};
use crate::calls::unmet::Unmet;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::DbError;
use cjin_store::StoredInventory;

pub(crate) fn listed_tests(store: &dyn RowStore, source: &str, unread: &mut Vec<Unmet>) -> Result<Vec<StoredInventory>, DbError> {
    let (mut kept, damage) = stored_listings(store, source)?;
    unread.extend(damage);
    let (links, damage) = read_links(store, "inventory", source, None)?;
    unread.extend(damage);
    let digests: Vec<_> = links.iter().filter_map(|(_, _, digest)| digest.as_deref()).collect();
    let usable = usable_sets(store, &digests)?;
    for (_, key, digest) in links {
        if digest.is_none_or(|id| !usable.contains(&id)) {
            kept.remove(&key);
        }
    }
    Ok(kept.into_values().filter(|inv| inv.failure.is_none()).collect())
}
