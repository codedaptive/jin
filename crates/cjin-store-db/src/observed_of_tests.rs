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
    let a = || Text("alpha".into());
    let pass = || Text("pass".into());
    let early = || row("first", a(), Int(10), pass(), Int(0), Int(0));
    let late = || row("last", a(), Int(30), Text("fail".into()), Int(0), Int(0));
    let other = || row("second", Text("beta".into()), Int(20), pass(), Int(0), Int(0));
    let unknown = |time| row("lost", Null, time, pass(), Int(0), Int(0));
    let version = |n| row("made", a(), Int(15), pass(), Int(0), Int(n));
    let sets = HashMap::from([(1, Ok(Some("b".into()))), (2, Err("bad tools".into()))]);
    let first = || Observation { id: "first".into(), outcome: "pass".into(), cjin: None };
    let last = || Observation { id: "last".into(), outcome: "fail".into(), cjin: None };
    let beta = || ("beta", Ok(vec![Observation { id: "second".into(), outcome: "pass".into(), cjin: None }]));
    let lost = |key| (key, Err(["lost", "unreadable key"]));
    let without_versions = || {
        let mut row = early();
        row.values.remove("versions");
        row
    };
    for (label, rows, builds, expected) in [
        ("ordered", vec![late(), other(), early()], Some(&sets), vec![("alpha", Ok(vec![first(), last()])), beta()]),
        ("forgotten", vec![row("gone", Null, Null, Null, Int(2), Null), early()], Some(&sets),
            vec![("alpha", Ok(vec![first()]))]),
        ("bogus", vec![early(), row("bad", a(), Int(12), Text("bogus".into()), Int(0), Int(0)), late(), other()],
            Some(&sets), vec![("alpha", Err(["bad", "outcome"])), beta()]),
        ("blob", vec![row("binary", a(), Int(10), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("alpha", Err(["binary", "outcome"]))]),
        ("dangling", vec![version(3)], Some(&sets), vec![("alpha", Err(["made", "no version set"]))]),
        ("set error", vec![version(2)], Some(&sets), vec![("alpha", Err(["made", "bad tools"]))]),
        ("missing versions", vec![without_versions()], Some(&HashMap::new()),
            vec![("alpha", Err(["first", "unreadable versions"]))]),
        ("legacy row", vec![without_versions()], None, vec![("alpha", Ok(vec![first()]))]),
        ("before retention", vec![version(3)], None,
            vec![("alpha", Ok(vec![Observation { id: "made".into(), outcome: "pass".into(), cjin: None }]))]),
        ("build", vec![version(1)], Some(&sets), vec![("alpha", Ok(vec![Observation {
            id: "made".into(), outcome: "pass".into(), cjin: Some("b".into()),
        }]))]),
        ("between", vec![early(), unknown(Int(15)), other()], Some(&sets), vec![lost("alpha"), beta()]),
        ("older than newest", vec![early(), late(), unknown(Int(20))], Some(&sets),
            vec![("alpha", Ok(vec![first(), last()]))]),
        ("tie", vec![unknown(Int(30)), late()], Some(&sets), vec![lost("alpha")]),
        ("unknown time", vec![late(), other(), unknown(Null)], Some(&sets), vec![lost("alpha"), lost("beta")]),
        ("only unreadable key", vec![unknown(Int(30))], Some(&sets), vec![lost("")]),
        ("only forgotten", vec![row("gone", Null, Null, Null, Int(2), Null)], Some(&sets), vec![]),
    ] {
        let actual = observed_of("test-name", &rows, builds);
        assert_eq!(actual.len(), expected.len(), "{label}");
        for (key, result) in expected {
            let found = actual.get(&("test-name".into(), key.into()));
            match result {
                Ok(records) => assert_eq!(found, Some(&Observed::Read(records)), "{label}: {key}"),
                Err([id, field]) => {
                    let Some(Observed::Missing(why)) = found else { panic!("{label}: {found:?}") };
                    for token in ["test-name", key, id, field] {
                        assert!(why.contains(token), "{label}: {token} absent from {why}");
                    }
                }
            }
        }
    }
}
