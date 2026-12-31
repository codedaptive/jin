use super::State;
use cjin_store::Live;
use std::collections::{BTreeMap, BTreeSet};

type Ids = BTreeSet<String>;

pub(super) fn live_ids(state: &State, live: &Live) -> (Ids, Ids, BTreeMap<String, Ids>) {
    let mut results = Ids::new();
    let mut receipts = Ids::new();
    let mut listings = BTreeMap::new();
    let settled = live.folders.iter().filter_map(|path| state.folders.get(&*path.to_string_lossy()))
        .chain(live.commits.iter().filter_map(|commit| state.commits.get(cjin_store::known_commit(Some(commit))?)))
        .map(|(_, holder)| {
            results.extend(holder.results.iter().cloned());
            (&holder.receipts, &holder.listings)
        });
    let open = state.call_holds.values().map(|(_, held)| (&held.receipts, &held.listings));
    for (proofs, keys) in settled.chain(open) {
        receipts.extend(proofs.iter().cloned());
        for (source, key) in keys {
            listings.entry(source.clone()).or_insert_with(Ids::new).insert(key.clone());
        }
    }
    (results, receipts, listings)
}

#[cfg(test)]
#[path = "live_ids_tests.rs"]
mod tests;
