// codechi:test zut
use crate::all_left_out;
use std::collections::BTreeSet;

#[test]
fn all_left_out_rows() {
    let left_out = BTreeSet::from([String::from("gen")]);
    for (names, count, expected) in [
        (vec![], 0, false),
        (vec!["gen/a.rs"], 0, true),
        (vec!["gen/a.rs", "gen/b.rs"], 2, true),
        (vec!["gen/a.rs", "gen/b.rs"], 3, false),
        (vec!["gen/a.rs", "gen/a.rs"], 2, false),
        (vec!["gen/a.rs", "src/b.rs"], 2, false),
        (vec!["gen/a.rs"], u64::MAX, false),
    ] {
        let names: Vec<_> = names.into_iter().map(String::from).collect();
        assert_eq!(all_left_out(&names, count, &left_out), expected, "{names:?}, {count}");
    }
}
