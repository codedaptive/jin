// codechi:test zut
use super::kept_build_reads;
use cjin_rows::{Row, STAT, WT};
use std::collections::BTreeSet;

#[test]
fn only_units_without_untracked_worktree_inputs_are_kept() {
    let edges = [BTreeSet::new(), [0].into(), BTreeSet::new(), BTreeSet::new()];
    let rows = [
        vec![Row::new(WT, "local", "a")],
        vec![Row::new(WT, "main.rs", "b")],
        vec![Row::new(WT, "lib.rs", "c")],
        vec![Row::new(STAT, "local", "d")],
    ];
    let untracked = [String::from("local")].into();
    for (index, expected) in [
        (0, None),
        (1, None),
        (2, Some(vec![Row::new(WT, "lib.rs", "c")])),
        (3, Some(vec![Row::new(STAT, "local", "d")])),
    ] {
        assert_eq!(kept_build_reads(index, &edges, &rows, &untracked), expected, "unit {index}");
    }
}
