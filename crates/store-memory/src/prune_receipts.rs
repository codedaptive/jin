use super::State;
use cjin_store::receipts_to_remove;
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune_receipts(state: &mut State, live: &BTreeSet<String>) -> u64 {
    let mut groups = HashMap::new();
    for (order, (id, receipt)) in (0_i64..).zip(&state.receipts) {
        groups.entry((&receipt.node, &receipt.level)).or_insert_with(Vec::new)
            .push((id.clone(), receipt.code.clone(), order));
    }
    let mut removed: BTreeSet<_> = groups.into_values()
        .flat_map(|receipts| receipts_to_remove(&receipts, live)).collect();
    for (id, receipt) in state.receipts.iter().rev() {
        if removed.is_empty() {
            return 0;
        }
        if !removed.contains(id) {
            for child in &receipt.children {
                removed.remove(child);
            }
        }
    }
    let mut count = 0;
    state.receipts.retain(|(id, _)| {
        let discard = removed.contains(id);
        count += u64::from(discard);
        !discard
    });
    state.receipt_commits.retain(|(id, _)| !removed.contains(id));
    state.receipt_envs.retain(|id, _| !removed.contains(id));
    state.receipt_digests.retain(|id, _| !removed.contains(id));
    count
}
