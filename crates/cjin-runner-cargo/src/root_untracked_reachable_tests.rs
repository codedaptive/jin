// codechi:test zut
use super::root_untracked_reachable::root_untracked_reachable;

#[test]
fn own_units_precede_shared_and_transitive_readers() {
    let edges = [[1].into(), [0].into(), [0].into(), [0].into(), [].into()];
    for (roots, order) in [(vec![2], vec![2, 0, 1]), (vec![3, 2], vec![3, 2, 0, 1])] {
        assert_eq!(root_untracked_reachable(roots.iter().copied(), &edges), order, "{roots:?}");
    }
}
