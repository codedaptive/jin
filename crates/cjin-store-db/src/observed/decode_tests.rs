// codechi:test zut
use super::decode;
use crate::observed::sets::Sets;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Float, Int, Null, Text}};
use cjin_rows::Reason;
use cjin_store::{Observation, RecordTime};
use std::collections::HashMap;

#[test]
fn decode_cases() {
    let sets: Sets = HashMap::from([(1, Ok(Some("build".into())))]);
    for (label, forgotten, versions, own, builds, expected) in [
        ("build", Int(0), Int(1), None, Some(&sets), Ok(Some("build"))),
        ("dangling", Int(0), Int(2), None, Some(&sets), Err("no version set")),
        ("forgotten text", Text("no".into()), Int(1), None, Some(&sets), Err("unreadable forgotten flag")),
        ("before retention", Int(0), Int(1), None, None, Ok(None)),
        ("own build", Int(0), Int(1), Some(Text("own".into())), Some(&sets), Ok(Some("own"))),
        ("own build, no set", Int(0), Int(0), Some(Text("own".into())), Some(&sets), Ok(Some("own"))),
        ("own build, text versions", Int(0), Text("bad".into()), Some(Text("own".into())), Some(&sets), Err("unreadable versions")),
        ("own build, dangling set", Int(0), Int(2), Some(Text("own".into())), Some(&sets), Err("no version set")),
        ("null build", Int(0), Int(1), Some(Null), Some(&sets), Ok(Some("build"))),
        ("null build, no set", Int(0), Int(0), Some(Null), Some(&sets), Ok(None)),
        ("int build", Int(0), Int(1), Some(Int(1)), Some(&sets), Err("unreadable build")),
        ("blob build", Int(0), Int(1), Some(Blob(vec![255])), Some(&sets), Err("unreadable build")),
        ("real build", Int(0), Int(1), Some(Float(1.5)), Some(&sets), Err("unreadable build")),
    ] {
        let mut row = StorageRow { values: [
            ("id".into(), Text("id".into())), ("time".into(), Int(7)),
            ("outcome".into(), Text("pass".into())), ("forgotten".into(), forgotten),
            ("versions".into(), versions),
        ].into() };
        row.values.extend(own.map(|own| (String::from("build"), own)));
        let expected = expected.map(|build| Observation {
            id: "id".into(), time: RecordTime::At(7), outcome: "pass".into(), cjin: build.map(str::to_string), reason: None, duration_ms: None,
        }).map_err(str::to_string);
        let output = StorageRow::from_pairs([("text", Text("log".into()))]);
        assert_eq!(decode(&row, builds, Some(&output)), expected, "{label}");
    }
}

#[test]
fn decode_reason_and_output() {
    let log = || Some(Text("log".into()));
    for (label, reason, output, expected) in [
        ("reason", Text("exit 3".into()), log(), Ok(Some(Reason::Exit(3)))),
        ("no reason", Null, log(), Ok(None)),
        ("blob reason", Blob(vec![0]), log(), Err("its reason is not text")),
        ("unknown reason", Text("Exit 3".into()), log(), Err("its reason is not one Jin writes")),
        ("blob output", Null, Some(Blob(vec![0])), Err("its output cannot be decoded")),
        ("missing output", Null, None, Err("its output cannot be read")),
    ] {
        let row = StorageRow::from_pairs([
            ("id", Text("id".into())), ("time", Int(7)), ("outcome", Text("fail".into())),
            ("forgotten", Int(0)), ("versions", Int(0)), ("reason", reason),
        ]);
        let output = output.map(|text| StorageRow::from_pairs([("text", text)]));
        let expected = expected.map(|reason| Observation {
            id: "id".into(), time: RecordTime::At(7), outcome: "fail".into(), cjin: None, reason, duration_ms: None,
        }).map_err(str::to_string);
        assert_eq!(decode(&row, None, output.as_ref()), expected, "{label}");
    }
}
