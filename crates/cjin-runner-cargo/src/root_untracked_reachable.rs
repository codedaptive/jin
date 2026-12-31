use std::collections::{BTreeSet, VecDeque};

pub(super) fn root_untracked_reachable(roots: impl IntoIterator<Item = usize>, edges: &[BTreeSet<usize>]) -> Vec<usize> {
    let mut pending: VecDeque<_> = roots.into_iter().collect();
    let mut reached = BTreeSet::new();
    let mut order = Vec::new();
    while let Some(i) = pending.pop_front() {
        if reached.insert(i) {
            order.push(i);
            pending.extend(&edges[i]);
        }
    }
    order
}
