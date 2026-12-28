// codechi:test zut
use crate::need_of;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;
use std::time::Duration;

#[test]
fn need_of_sums_known_milliseconds_and_clamps_negative_totals() {
    let cases = ["a", "b", "missing"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    for (durations, selected, expected) in [
        (vec![], vec![0], 0),
        (vec![("a", 300), ("b", 450)], vec![0, 1, 2], 750),
        (vec![("a", -300), ("b", 450)], vec![0, 1], 150),
        (vec![("a", -500), ("b", 450)], vec![0, 1], 0),
        (vec![("a", 300)], vec![], 0),
    ] {
        let durations: BTreeMap<String, i64> = durations.into_iter().map(|(id, ms)| (id.into(), ms)).collect();
        let selected: Vec<_> = selected.into_iter().map(|i| &cases[i]).collect();
        assert_eq!(need_of(&durations, &selected), Duration::from_millis(expected), "{durations:?} {selected:?}");
    }
}
