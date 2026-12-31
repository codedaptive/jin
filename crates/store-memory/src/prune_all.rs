use super::{live_ids::live_ids, prune::prune, prune_receipts::prune_receipts, State};
use cjin_store::{Prune, Pruned};

pub(super) fn prune_all(state: &mut State, request: &Prune) -> Result<Pruned, String> {
    let Some(live) = &request.live else {
        return Err("prune_all: git did not name the live folders and branches; nothing removed".into());
    };
    let (live_results, live_receipts, listings) = live_ids(state, live);
    let current = request.versions.iter().filter_map(|(runner, tools)| state.version(runner, tools)).collect();
    let receipts = prune_receipts(state, &live_receipts);
    let (results, outputs) = prune(state, &current, &live_results, &listings);
    Ok(Pruned { results, receipts, outputs, ..Pruned::default() })
}
