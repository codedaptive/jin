use super::{prune::prune, State};
use cjin_store::receipts_to_remove;
use std::collections::BTreeSet;

pub(super) fn prune_receipts(state: &mut State, node: &str, level: &str) {
    let receipts: Vec<_> = (0_i64..).zip(&state.receipts)
        .filter(|(_, (_, r))| r.node == node && r.level == level)
        .map(|(order, (id, r))| (id.clone(), r.code.clone(), order))
        .collect();
    let relied_on = state.receipts.iter().flat_map(|(_, r)| r.children.iter().cloned()).collect();
    let removed = receipts_to_remove(&receipts, &relied_on);
    let mut tests = BTreeSet::new();
    state.receipts.retain(|(id, receipt)| {
        if !removed.contains(id) {
            return true;
        }
        tests.extend(receipt.tests.iter().map(|held| held.test.clone()));
        false
    });
    prune(state, &Vec::from_iter(tests), vec![]);
}
