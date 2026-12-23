use super::{live_ids::live_ids, prune::prune, prune_listings::prune_listings, prune_receipts::prune_receipts, State};
use cjin_store::{Live, Prune, Pruned};

pub(super) fn prune_all(state: &mut State, request: &Prune, live: &Live) -> Pruned {
    let (live_results, live_receipts) = live_ids(state, live);
    let current = request.versions.iter().filter_map(|(runner, tools)| state.version(runner, tools)).collect();
    let receipts = prune_receipts(state, &live_receipts);
    let (results, outputs) = prune(state, &current, &live_results);
    prune_listings(state);
    Pruned { results, receipts, outputs, ..Pruned::default() }
}
