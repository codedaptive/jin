// codechi:test zut
use super::*;

#[test]
fn retains_all_receipts_on_recent_codes_and_relied_on_children() {
    let receipts = [
        ("b1", "b", 1), ("a1", "a", 2), ("a2", "a", 3), ("c", "c", 4),
        ("d", "d", 5), ("e", "e", 6), ("f", "f", 7), ("b2", "b", 8), ("b3", "b", 9),
    ].map(|(id, code, order)| (id.into(), code.into(), order));
    for (case, relied_on, removed) in [
        ("all runs on five distinct codes", vec![], vec!["a1", "a2"]),
        ("relied on child", vec!["a1"], vec!["a2"]),
    ] {
        assert_eq!(
            receipts_to_remove(&receipts, &relied_on.into_iter().map(String::from).collect()),
            removed.into_iter().map(String::from).collect::<BTreeSet<_>>(),
            "{case}"
        );
    }
}
