use super::{group_keys::group_keys, sweep, State};
use cjin_store::listings_to_remove;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn prune_listings(state: &mut State, held: &BTreeMap<String, BTreeSet<String>>) {
    let mut roots = BTreeMap::new();
    for ((source, key), (time, _)) in &state.inventories {
        roots.entry(source.clone()).or_insert_with(Vec::new).push((key.clone(), *time));
    }
    let mut groups = Vec::new();
    let empty = BTreeSet::new();
    for (source, listings) in roots {
        for key in listings_to_remove(&listings, held.get(&source).unwrap_or(&empty)) {
            if let Some((_, inv)) = state.inventories.remove(&(source.clone(), key)) {
                groups.extend(group_keys(&inv.rows));
            }
        }
    }
    sweep::sweep(state, groups);
}
