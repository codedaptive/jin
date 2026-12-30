use super::{Key, State};
use cjin_store::StoredInventory;

pub(super) fn insert_inventory(state: &mut State, source: &str, inv: StoredInventory, ended_ms: Option<i64>) -> Key {
    let listing = (source.to_owned(), inv.key.clone());
    state.seq += 1;
    let stamp = ended_ms.unwrap_or_else(|| {
        state.inventories.range((source.to_owned(), String::new())..)
            .take_while(|((name, _), _)| name == source)
            .fold(state.seq, |next, (_, (stamp, _))| next.max(stamp.saturating_add(1)))
    });
    state.inventories.insert(listing.clone(), (stamp, inv));
    listing
}

#[cfg(test)]
#[path = "insert_inventory_tests.rs"]
mod tests;
