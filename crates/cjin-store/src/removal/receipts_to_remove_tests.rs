// codechi:test zut
use super::*;

#[test]
fn retains_all_receipts_on_the_two_newest_codes() {
    let receipts = [
        ("b1", "b", 1), ("a1", "a", 2), ("a2", "a", 3), ("c", "c", 4),
        ("d", "d", 5), ("e", "e", 6), ("f", "f", 7), ("b2", "b", 8), ("b3", "b", 9),
    ].map(|(id, code, order)| (id.into(), code.into(), order));
    for (live, expected) in [
        (BTreeSet::new(), BTreeSet::from(["a1".into(), "a2".into(), "c".into(), "d".into(), "e".into()])),
        (BTreeSet::from(["a1".into()]), BTreeSet::from(["a2".into(), "c".into(), "d".into(), "e".into()])),
    ] {
        assert_eq!(receipts_to_remove(&receipts, &live), expected, "live: {live:?}");
    }
}
