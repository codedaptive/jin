// codechi:test zut
use super::output_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Null, Text}};
use std::collections::HashMap;

#[test]
fn output_requires_a_matching_integer_serial() {
    let outputs = HashMap::from([
        (0, StorageRow::from_pairs([("text", Text("other".into()))])),
        (7, StorageRow::from_pairs([("text", Text("log".into()))])),
    ]);
    for (label, serial, expected) in [
        ("found", Int(7), Some(Text("log".into()))),
        ("absent", Int(8), None),
        ("null", Null, None),
        ("text", Text("x".into()), None),
    ] {
        let row = StorageRow::from_pairs([("serial", serial)]);
        assert_eq!(output_of(&row, &outputs).and_then(|out| out.get("text")), expected.as_ref(), "{label}");
    }
}
