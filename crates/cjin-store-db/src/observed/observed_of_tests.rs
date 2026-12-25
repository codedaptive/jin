// codechi:test zut
use super::observed_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_store::{MissingHistory, Observation, Observed, RecordTime::At};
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
    let first = || Observation { id: "idx1".into(), time: At(10), outcome: "pass".into(), cjin: None };
    let last = || Observation { id: "idx2".into(), time: At(30), outcome: "fail".into(), cjin: None };
    let second = || ("kx2", Observed::Read(vec![Observation { id: "idx3".into(), time: At(20), outcome: "pass".into(), cjin: None }]));
    let missing = |unread, readable| Observed::Missing(MissingHistory { unread, readable });
    let keyless = |id: &str| (id.to_string(), "unreadable key".into());
    let lost = |key, readable| (key, missing(vec![keyless("idx4")], readable));
    let another = |time| row("idx9", Null, Int(time), pass(), Int(0), Int(0));
    let damaged = || row("idx8", a(), Int(30), Null, Int(0), Int(0));
    let damage = || ("idx8".into(), "unreadable outcome".into());
    let without_versions = || {
        let mut row = early();
        row.values.remove("versions");
        row
    };
    let mixed = [early(), row("idx7", a(), Int(12), Text("bogus".into()), Int(0), Int(0)), other()];
    assert_eq!(observed_of("testx", &mixed, Some(&sets), &["kx1".into()].into()), HashMap::from([
        (("testx".into(), "kx1".into()), missing(vec![
            ("idx1".into(), "unreadable inputs".into()), ("idx7".into(), "unknown outcome".into()),
        ], vec![])),
        (("testx".into(), "kx2".into()), second().1),
    ]));
    for (label, rows, builds, expected) in [
        ("ordered", vec![late(), other(), early()], Some(&sets), vec![("kx1", Observed::Read(vec![first(), last()])), second()]),
        ("forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null), early()], Some(&sets),
            vec![("kx1", Observed::Read(vec![first()]))]),
        ("bogus", vec![early(), row("idx7", a(), Int(12), Text("bogus".into()), Int(0), Int(0)), late(), other()],
            Some(&sets), vec![("kx1", missing(vec![("idx7".into(), "unknown outcome".into())], vec![first(), last()])), second()]),
        ("blob", vec![row("idx8", a(), Int(10), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("kx1", missing(vec![damage()], vec![]))]),
        ("two unreadable", vec![row("idx7", a(), Int(12), Text("bogus".into()), Int(0), Int(0)),
            row("idx8", a(), Int(30), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("kx1", missing(vec![("idx7".into(), "unknown outcome".into()), damage()], vec![]))]),
        ("set error", vec![version(2)], Some(&sets), vec![("kx1", missing(vec![("idx5".into(), "unreadable tools".into())], vec![]))]),
        ("missing versions", vec![without_versions()], Some(&HashMap::new()),
            vec![("kx1", missing(vec![("idx1".into(), "unreadable versions".into())], vec![]))]),
        ("legacy row", vec![without_versions()], None, vec![("kx1", Observed::Read(vec![first()]))]),
        ("before retention", vec![version(3)], None,
            vec![("kx1", Observed::Read(vec![Observation { id: "idx5".into(), time: At(15), outcome: "pass".into(), cjin: None }]))]),
        ("build", vec![version(1)], Some(&sets), vec![("kx1", Observed::Read(vec![Observation {
            id: "idx5".into(), time: At(15), outcome: "pass".into(), cjin: Some("b".into()),
        }]))]),
        ("between", vec![early(), unknown(Int(15)), other()], Some(&sets), vec![lost("kx1", vec![first()]), second()]),
        ("older than newest", vec![early(), late(), unknown(Int(20))], Some(&sets),
            vec![("kx1", Observed::Read(vec![first(), last()]))]),
        ("tie", vec![unknown(Int(30)), late()], Some(&sets), vec![lost("kx1", vec![last()])]),
        ("unknown time", vec![late(), other(), unknown(Null)], Some(&sets),
            vec![lost("kx1", vec![last()]), lost("kx2", vec![Observation {
                id: "idx3".into(), time: At(20), outcome: "pass".into(), cjin: None,
            }])]),
        ("only unreadable keys", vec![unknown(Int(30)), another(40)], Some(&sets),
            vec![("", missing(vec![keyless("idx4"), keyless("idx9")], vec![]))]),
        ("keyless tie", vec![another(30), unknown(Int(30)), row("idx1", Null, Int(10), pass(), Int(0), Int(0)), late()],
            Some(&sets), vec![("kx1", missing(vec![keyless("idx4"), keyless("idx9")], vec![last()]))]),
        ("two newer", vec![early(), unknown(Int(20)), another(30)], Some(&sets),
            vec![("kx1", missing(vec![keyless("idx4"), keyless("idx9")], vec![first()]))]),
        ("newer than damage", vec![damaged(), unknown(Int(40))], Some(&sets),
            vec![("kx1", missing(vec![damage(), keyless("idx4")], vec![]))]),
        ("damage sets cutoff", vec![early(), damaged(), unknown(Int(20))], Some(&sets),
            vec![("kx1", missing(vec![damage()], vec![first()]))]),
        ("own and keyless errors", vec![unknown(Null), row("idx9", a(), Int(30), Null, Int(0), Int(0)),
            damaged(), row("idx7", a(), Null, Null, Int(0), Int(0))], Some(&sets),
            vec![("kx1", missing(vec![damage(), ("idx9".into(), "unreadable outcome".into()),
                keyless("idx4"), ("idx7".into(), "unreadable time".into())], vec![]))]),
        ("only forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null)], Some(&sets), vec![]),
    ] {
        let actual = observed_of("testx", &rows, builds, &Default::default());
        assert_eq!(actual.len(), expected.len(), "{label}");
        for (key, result) in expected {
            let found = actual.get(&("testx".into(), key.into()));
            assert_eq!(found, Some(&result), "{label}: {key}");
            if let Some(Observed::Missing(history)) = found {
                for (_, why) in &history.unread {
                    let ids = rows.iter().filter_map(|row| match row.get("id") {
                        Some(Text(id)) => Some(id.as_str()),
                        _ => None,
                    });
                    assert!(ids.chain(["testx", key]).all(|token| token.is_empty() || !why.contains(token)), "{label}: {why}");
                }
            }
        }
    }
}
