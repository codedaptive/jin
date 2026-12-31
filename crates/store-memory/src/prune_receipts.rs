use super::State;
use cjin_store::receipts_to_remove;
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune_receipts(state: &mut State, live: &BTreeSet<String>) -> u64 {
    let mut groups = HashMap::new();
    for (order, (id, receipt)) in (0_i64..).zip(state.standing_receipts()) {
        groups.entry((&receipt.node, &receipt.level)).or_insert_with(Vec::new)
            .push((id.clone(), receipt.code.clone(), order));
    }
    let mut removed: BTreeSet<_> = groups.into_values()
        .flat_map(|receipts| receipts_to_remove(&receipts, live)).collect();
    loop {
        if removed.is_empty() {
            return 0;
        }
        let children: Vec<_> = state.standing_receipts()
            .filter(|(id, _)| !removed.contains(id))
            .flat_map(|(_, receipt)| &receipt.children)
            .filter(|child| removed.contains(*child)).collect();
        if children.is_empty() {
            break;
        }
        for child in children {
            removed.remove(child);
        }
    }
    state.delete_receipts(&removed)
}

#[cfg(test)]
#[path = "prune_receipts_tests.rs"]
mod tests;
