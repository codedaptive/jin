use std::collections::BTreeSet;

pub(super) fn combined(index: usize, edges: &[BTreeSet<usize>], rows: &[Vec<cjin_rows::Row>]) -> Vec<cjin_rows::Row> {
    let mut result = BTreeSet::new();
    for i in super::root_untracked_reachable::root_untracked_reachable([index], edges) {
        result.extend(rows[i].iter().cloned());
    }
    result.into_iter().collect()
}
