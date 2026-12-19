// codechi:test zut
use super::TracerFaults;

#[test]
fn groups_unique_tests_in_entry_and_id_order() {
    let faults = TracerFaults::default();
    for (entry, ids) in [("lost", ["z", "b"]), ("absent", ["b", "b"]), ("lost", ["a", "b"])] {
        faults.record(entry, ids);
    }
    assert_eq!(faults.list(), [
        ("absent".into(), vec!["b".into()]),
        ("lost".into(), vec!["a".into(), "b".into(), "z".into()]),
    ]);
}
