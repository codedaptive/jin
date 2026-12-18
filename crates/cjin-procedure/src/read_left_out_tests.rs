// codechi:test zut
use crate::read_left_out::read_left_out;
use cjin_rows::{Row, LIST, OUT, STAT, WT};
use std::collections::BTreeSet;

#[test]
fn first_read_of_a_left_out_path() {
    let left = BTreeSet::from(["a", "b", "data/x", "data/y", "mixed/x"].map(String::from));
    let tracked = BTreeSet::from(["a", "b", "data/x", "data/y", "mixed/x", "mixed/y", "held"].map(String::from));
    for (rows, expected) in [
        (vec![(WT, "b"), (STAT, "a")], Some("b")),
        (vec![(WT, "held"), (STAT, "a")], Some("a")),
        (vec![(LIST, "a"), (OUT, "b")], Some("a")),
        (vec![(LIST, "data")], Some("data")),
        (vec![(WT, "data")], Some("data")),
        (vec![(STAT, "data")], Some("data")),
        (vec![(LIST, "mixed")], None),
        (vec![(WT, "held")], None),
    ] {
        let reads: Vec<_> = rows.iter().map(|(kind, name)| Row::new(kind, *name, "hash")).collect();
        assert_eq!(read_left_out(&reads, &left, &tracked).as_deref(), expected, "{rows:?}");
    }
}
