use super::{Key, State};
use cjin_store::Live;
use std::collections::BTreeSet;

pub(super) fn live_ids(state: &State, live: &Live) -> (BTreeSet<String>, BTreeSet<String>, BTreeSet<Key>) {
    let mut results = BTreeSet::new();
    let mut receipts = BTreeSet::new();
    let mut listings = BTreeSet::new();
    for record in live.folders.iter().filter_map(|path| state.folders.get(path))
        .chain(live.commits.iter().filter_map(|commit| state.commits.get(commit)))
    {
        let (holder, held) = record.as_ref();
        results.extend(holder.results.iter().cloned());
        receipts.extend(holder.receipts.iter().cloned());
        listings.extend(held.iter().cloned());
    }
    (results, receipts, listings)
}
