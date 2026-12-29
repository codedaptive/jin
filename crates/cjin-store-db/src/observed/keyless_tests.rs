// codechi:test zut
use crate::observed::key_times;
use crate::observed::keyless;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime::At;

#[test]
fn older_keyless_rows_are_reported_only_outside_the_windows() {
    let unknown = |id: &str, time| StorageRow::new(values(&[("id", id)], &[("time", time)]));
    let keyed = StorageRow::new(values(&[("key", "k")], &[("time", 3)]));
    let rows = [unknown("b", 2), unknown("tie", 3), unknown("a", 1), keyed];
    let (groups, unread) = keyless(&rows, &key_times(&rows));
    assert_eq!(groups["k"].1, [(At(3), "tie")]);
    assert_eq!(unread, [("a".into(), "unreadable key".into()), ("b".into(), "unreadable key".into())]);
    let (groups, unread) = keyless(&rows[..3], &key_times(&rows[..3]));
    assert_eq!(groups[""].1, [(At(1), "a"), (At(2), "b"), (At(3), "tie")]);
    assert!(unread.is_empty());
}
