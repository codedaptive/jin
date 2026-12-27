use super::{live_ids::live_ids, prune::prune, prune_listings::prune_listings, prune_receipts::prune_receipts, State};
use cjin_store::{hold_times, Live, Prune, Pruned, RunnerKinds};
use std::time::SystemTime;

pub(super) fn prune_all(
    state: &mut State, request: &Prune, live: &Live, now: SystemTime, started: Option<i64>, kinds: &RunnerKinds,
) -> Pruned {
    let (_, cutoff) = hold_times(now);
    state.call_holds.retain(|_, (written, _)| *written >= cutoff);
    let mut released = state.doomed.clone();
    let mut open = std::collections::BTreeSet::new();
    for (_, held) in state.call_holds.values() {
        open.extend(held.results.iter().cloned());
        for id in &held.receipts {
            released.remove(id);
        }
    }
    let (live_results, live_receipts, live_listings) = live_ids(state, live);
    let current = request.versions.iter()
        .filter(|((_, root), _)| !root.is_empty())
        .filter_map(|((runner, root), tools)| state.version(runner, root, tools))
        .collect();
    let receipts = state.delete_receipts(&released) + prune_receipts(state, &live_receipts);
    let (results, outputs) = prune(state, &current, &live_results, &open, started, kinds);
    prune_listings(state, &live_listings);
    Pruned { results, receipts, outputs, ..Pruned::default() }
}

#[cfg(test)]
#[path = "prune_all_tests.rs"]
mod tests;
