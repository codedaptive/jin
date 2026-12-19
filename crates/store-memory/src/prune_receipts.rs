use super::{prune::prune, State};
use cjin_store::receipts_to_remove;
use std::collections::{BTreeSet, HashMap};

pub(super) fn prune_receipts(state: &mut State, node: &str, level: &str) {
    let mut pending = BTreeSet::from([(node.to_owned(), level.to_owned())]);
    let mut released: HashMap<String, BTreeSet<String>> = HashMap::new();
    while let Some((node, level)) = pending.pop_first() {
        let receipts: Vec<_> = (0_i64..).zip(&state.receipts)
            .filter(|(_, (_, r))| r.node == node && r.level == level)
            .map(|(order, (id, r))| (id.clone(), r.code.clone(), order))
            .collect();
        let removed = unpinned(state, &receipts);
        if removed.is_empty() {
            continue;
        }
        let mut children = BTreeSet::new();
        state.receipts.retain(|(id, receipt)| {
            if !removed.contains(id) {
                return true;
            }
            children.extend(receipt.children.iter().cloned());
            for held in &receipt.tests {
                released.entry(held.test.clone()).or_default().insert(held.result.clone());
            }
            false
        });
        pending.extend(state.receipts.iter().filter(|(id, _)| children.contains(id))
            .map(|(_, r)| (r.node.clone(), r.level.clone())));
    }
    if released.is_empty() {
        return;
    }
    for held in state.receipts.iter().flat_map(|(_, r)| &r.tests) {
        if let Some(results) = released.get_mut(&held.test) {
            results.remove(&held.result);
        }
    }
    released.retain(|_, results| !results.is_empty());
    prune(state, &Vec::from_iter(released.keys().cloned()), vec![], Some(&released));
}

fn unpinned(state: &State, receipts: &[(String, String, i64)]) -> BTreeSet<String> {
    let mut removed = receipts_to_remove(receipts);
    for (id, receipt) in state.receipts.iter().rev() {
        if removed.is_empty() {
            break;
        }
        if !removed.contains(id) {
            for child in &receipt.children {
                removed.remove(child);
            }
        }
    }
    removed
}
