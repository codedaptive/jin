// codechi:test zut
use super::combined::combined;
use cjin_rows::{Row, WT};
use std::collections::BTreeSet;

#[test]
fn combined_deduplicates_only_reachable_rows() {
    let edges = [BTreeSet::from([1]), BTreeSet::from([2]), BTreeSet::new(), BTreeSet::new()];
    let row = |name: &str| Row::new(WT, name, "hash");
    let rows = [vec![row("a"), row("b")], vec![row("b")], vec![row("c")], vec![row("d")]];
    for (index, expected) in [
        (0, vec![row("a"), row("b"), row("c")]),
        (1, vec![row("b"), row("c")]),
        (3, vec![row("d")]),
    ] {
        assert_eq!(combined(index, &edges, &rows), expected, "unit {index}");
    }
}
