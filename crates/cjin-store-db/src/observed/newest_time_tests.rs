// codechi:test zut
use super::newest_time;
use cjin_store::RecordTime::{At, Unreadable};
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};

#[test]
fn a_time_that_cannot_be_read_counts_as_newest() {
    for (case, time, expected) in [
        ("int", Some(Int(30)), At(30)),
        ("text", Some(Text("never".into())), Unreadable),
        ("absent", None, Unreadable),
    ] {
        let row = StorageRow { values: time.map(|time| ("time".to_string(), time)).into_iter().collect() };
        assert_eq!(newest_time(&row), expected, "{case}");
    }
}
