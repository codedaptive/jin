// codechi:test zut
use super::observed_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_store::{Observation, Observed};
use std::collections::HashMap;

#[test]
fn records_by_key() {
    let row = |id: &str, key, time, outcome, forgotten, versions| StorageRow {
        values: [
            ("id".into(), Text(id.into())), ("key".into(), key), ("time".into(), time),
            ("outcome".into(), outcome), ("forgotten".into(), forgotten), ("versions".into(), versions),
        ].into(),
    };
    let a = || Text("kx1".into());
    let pass = || Text("pass".into());
    let early = || row("idx1", a(), Int(10), pass(), Int(0), Int(0));
    let late = || row("idx2", a(), Int(30), Text("fail".into()), Int(0), Int(0));
    let other = || row("idx3", Text("kx2".into()), Int(20), pass(), Int(0), Int(0));
    let unknown = |time| row("idx4", Null, time, pass(), Int(0), Int(0));
    let version = |n| row("idx5", a(), Int(15), pass(), Int(0), Int(n));
    let sets = HashMap::from([(1, Ok(Some("b".into()))), (2, Err("unreadable tools".into()))]);
    let first = || Observation { id: "idx1".into(), outcome: "pass".into(), cjin: None };
    let last = || Observation { id: "idx2".into(), outcome: "fail".into(), cjin: None };
    let second = || ("kx2", Observed::Read(vec![Observation { id: "idx3".into(), outcome: "pass".into(), cjin: None }]));
    let lost = |key| (key, Observed::Missing("unreadable key".into()));
    let without_versions = || {
        let mut row = early();
        row.values.remove("versions");
        row
    };
    for (label, rows, builds, expected) in [
        ("ordered", vec![late(), other(), early()], Some(&sets), vec![("kx1", Observed::Read(vec![first(), last()])), second()]),
        ("forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null), early()], Some(&sets),
            vec![("kx1", Observed::Read(vec![first()]))]),
        ("bogus", vec![early(), row("idx7", a(), Int(12), Text("bogus".into()), Int(0), Int(0)), late(), other()],
            Some(&sets), vec![("kx1", Observed::Missing("unknown outcome".into())), second()]),
        ("blob", vec![row("idx8", a(), Int(10), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("kx1", Observed::Missing("unreadable outcome".into()))]),
        ("dangling", vec![version(3)], Some(&sets), vec![("kx1", Observed::Missing("no version set".into()))]),
        ("set error", vec![version(2)], Some(&sets), vec![("kx1", Observed::Missing("unreadable tools".into()))]),
        ("missing versions", vec![without_versions()], Some(&HashMap::new()),
            vec![("kx1", Observed::Missing("unreadable versions".into()))]),
        ("legacy row", vec![without_versions()], None, vec![("kx1", Observed::Read(vec![first()]))]),
        ("before retention", vec![version(3)], None,
            vec![("kx1", Observed::Read(vec![Observation { id: "idx5".into(), outcome: "pass".into(), cjin: None }]))]),
        ("build", vec![version(1)], Some(&sets), vec![("kx1", Observed::Read(vec![Observation {
            id: "idx5".into(), outcome: "pass".into(), cjin: Some("b".into()),
        }]))]),
        ("between", vec![early(), unknown(Int(15)), other()], Some(&sets), vec![lost("kx1"), second()]),
        ("older than newest", vec![early(), late(), unknown(Int(20))], Some(&sets),
            vec![("kx1", Observed::Read(vec![first(), last()]))]),
        ("tie", vec![unknown(Int(30)), late()], Some(&sets), vec![lost("kx1")]),
        ("unknown time", vec![late(), other(), unknown(Null)], Some(&sets), vec![lost("kx1"), lost("kx2")]),
        ("only unreadable key", vec![unknown(Int(30))], Some(&sets), vec![lost("")]),
        ("only forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null)], Some(&sets), vec![]),
    ] {
        let actual = observed_of("testx", &rows, builds);
        assert_eq!(actual.len(), expected.len(), "{label}");
        for (key, result) in expected {
            let found = actual.get(&("testx".into(), key.into()));
            assert_eq!(found, Some(&result), "{label}: {key}");
            if let Some(Observed::Missing(why)) = found {
                let ids = rows.iter().filter_map(|row| match row.get("id") {
                    Some(Text(id)) => Some(id.as_str()),
                    _ => None,
                });
                assert!(ids.chain(["testx", key]).all(|token| token.is_empty() || !why.contains(token)), "{label}: {why}");
            }
        }
    }
}
