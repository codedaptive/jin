use super::State;
use cjin_store::Live;
use std::collections::BTreeSet;

pub(super) fn live_ids(state: &State, live: &Live) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut results = BTreeSet::new();
    let mut receipts = BTreeSet::new();
    for holder in live.folders.iter().filter_map(|path| state.folders.get(path))
        .chain(live.commits.iter().filter_map(|commit| state.commits.get(commit)))
    {
        results.extend(holder.results.iter().cloned());
        receipts.extend(holder.receipts.iter().cloned());
    }
    (results, receipts)
}
