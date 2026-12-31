use super::{group_keys::group_keys, Key, State};
use cjin_store::KEPT_CODES;
use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune_listings(state: &mut State, live: &BTreeSet<Key>, groups: &mut Vec<Key>) {
    let mut sources = HashMap::new();
    for (key, &time) in &state.listing_order {
        sources.entry(&key.0).or_insert_with(Vec::new).push((Reverse(time), key));
    }
    for mut listings in sources.into_values() {
        listings.sort_unstable();
        for (_, key) in listings.into_iter().skip(KEPT_CODES) {
            if live.contains(key) {
                continue;
            }
            if let Some(inv) = state.inventories.remove(key) {
                groups.extend(group_keys(&inv.rows));
            }
        }
    }
    state.listing_order.retain(|key, _| state.inventories.contains_key(key));
}
