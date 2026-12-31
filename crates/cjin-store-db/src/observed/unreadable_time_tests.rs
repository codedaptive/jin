// codechi:test zut
use super::unreadable_time;
use crate::support::predicates::values;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime::{At, Unreadable};

#[test]
fn standing_and_registration_times() {
    let readable = StorageRow::new(values(&[], &[("time", 10)]));
    let damaged = StorageRow::new(values(&[("time", "never")], &[]));
    for (case, time, registration, expected) in [
        ("both readable", Some(At(10)), &readable, false),
        ("standing unreadable", Some(Unreadable), &readable, true),
        ("registration unreadable", Some(At(10)), &damaged, true),
        ("no standing record", None, &readable, false),
    ] {
        assert_eq!(unreadable_time(time, registration), expected, "{case}");
    }
}
