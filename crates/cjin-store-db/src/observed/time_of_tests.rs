// codechi:test zut
use super::time_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text, Timestamp}};

#[test]
fn only_the_schema_int_is_a_readable_time() {
    for (case, time, expected) in [
        ("int", Some(Int(30)), Some(30)),
        ("not the schema's int", Some(Timestamp(40)), None),
        ("text", Some(Text("never".into())), None),
        ("null", Some(Null), None),
        ("absent", None, None),
    ] {
        let row = StorageRow { values: time.map(|time| ("time".to_string(), time)).into_iter().collect() };
        assert_eq!(time_of(&row), expected, "{case}");
    }
}
