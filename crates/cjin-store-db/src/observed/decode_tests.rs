// codechi:test zut
use super::decode;
use crate::observed::sets::Sets;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};
use cjin_store::{Observation, RecordTime};
use std::collections::HashMap;

#[test]
fn decode_cases() {
    let sets: Sets = HashMap::from([(1, Ok(Some("build".into())))]);
    for (label, forgotten, versions, builds, expected) in [
        ("build", Int(0), Int(1), Some(&sets), Ok(Some("build"))),
        ("dangling", Int(0), Int(2), Some(&sets), Err("no version set")),
        ("forgotten text", Text("no".into()), Int(1), Some(&sets), Err("unreadable forgotten flag")),
        ("before retention", Int(0), Int(1), None, Ok(None)),
    ] {
        let row = StorageRow { values: [
            ("id".into(), Text("id".into())), ("time".into(), Int(7)),
            ("outcome".into(), Text("pass".into())), ("forgotten".into(), forgotten),
            ("versions".into(), versions),
        ].into() };
        let expected = expected.map(|build| Observation {
            id: "id".into(), time: RecordTime::At(7), outcome: "pass".into(), cjin: build.map(str::to_string),
        }).map_err(str::to_string);
        assert_eq!(decode(&row, builds), expected, "{label}");
    }
}
