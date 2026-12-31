// codechi:test zut
use crate::observed::key_times;
use crate::observed::keyless;
use crate::observed::keyless_missing;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;
use std::collections::HashSet;

#[test]
fn only_keys_made_missing_by_keyless_rows_are_returned() {
    let keyed = |key: &str, time| StorageRow::new(values(&[("key", key)], &[("time", time)]));
    let lost = || StorageRow::new(values(&[("id", "lost")], &[("time", 20)]));
    for (case, rows, expected) in [
        ("newer", vec![keyed("k", 10), lost()], HashSet::from(["k"])),
        ("older", vec![lost(), keyed("k", 30), keyed("j", 40)], HashSet::new()),
        ("between", vec![keyed("k", 10), lost(), keyed("j", 30)], HashSet::from(["k"])),
        ("only keyless", vec![lost()], HashSet::new()),
    ] {
        assert_eq!(keyless_missing(&keyless(&rows, &key_times(&rows)).0), expected, "{case}");
    }
}
