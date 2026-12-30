// codechi:test zut
use super::observed_of;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Blob, Int, Null, Text}};
use cjin_store::{DamagedRecord, Observation, RecordTime::{At, Unreadable}, Recorded};
use std::collections::HashMap;

#[test]
fn records_by_key() {
    let row = |id: &str, key, time, outcome, forgotten, versions| StorageRow {
        values: [
            ("id".into(), Text(id.into())), ("key".into(), key), ("time".into(), time),
            ("outcome".into(), outcome), ("forgotten".into(), forgotten), ("versions".into(), versions),
            ("serial".into(), Int(id[3..].parse().unwrap())),
        ].into(),
    };
    let a = || Text("kx1".into());
    let pass = || Text("pass".into());
    let early = || row("idx1", a(), Int(10), pass(), Int(0), Int(0));
    let late = || row("idx2", a(), Int(30), Text("fail".into()), Int(0), Int(0));
    let other = || row("idx3", Text("kx2".into()), Int(20), pass(), Int(0), Int(0));
    let unknown = |time| row("idx4", Null, time, pass(), Int(0), Int(0));
    let version = |n| row("idx5", a(), Int(15), pass(), Int(0), Int(n));
    let bogus = || row("idx7", a(), Int(12), Text("bogus".into()), Int(0), Int(0));
    let another = |time| row("idx9", Null, Int(time), pass(), Int(0), Int(0));
    let damaged = || row("idx8", a(), Int(30), Null, Int(0), Int(0));
    let without_versions = || {
        let mut row = early();
        row.values.remove("versions");
        row
    };
    let sets = HashMap::from([(1, Ok(Some("b".into()))), (2, Err("unreadable tools".into()))]);
    let outputs: HashMap<_, _> = (1..=9)
        .map(|serial| (serial, StorageRow::from_pairs([("text", Text("log".into()))]))).collect();
    let read = |id: &str, time, outcome: &str, cjin: Option<&str>| Recorded::Read(Observation {
        id: id.into(), time: At(time), outcome: outcome.into(), cjin: cjin.map(String::from), reason: None, duration_ms: None,
    });
    let bad = |id: &str, time, reason: &str| Recorded::Damaged(DamagedRecord { time, id: id.into(), reason: reason.into() });
    let first = || read("idx1", 10, "pass", None);
    let last = || read("idx2", 30, "fail", None);
    let second = || ("kx2", vec![read("idx3", 20, "pass", None)]);
    let keyless = |id, time| bad(id, time, "unreadable key");
    let damage = || bad("idx8", At(30), "unreadable outcome");
    let unknown_outcome = || bad("idx7", At(12), "unknown outcome");
    let kinds = Default::default();
    let mixed = [early(), bogus(), other()];
    let error = row("idx1", a(), Int(10), Text("error".into()), Int(0), Int(0));
    let skip = StorageRow::from_pairs([("text", Text("the test was skipped when run, so it proves nothing".into()))]);
    let declared = [("unit".into(), "swift".into())].into();
    let history = observed_of("unit:suite:case", &[error], None, &[(1, skip)].into(), &Default::default(), &declared);
    assert_eq!(history[&("unit:suite:case".into(), "kx1".into())], vec![read("idx1", 10, "skipped", None)]);
    assert_eq!(observed_of("testx", &mixed, Some(&sets), &outputs, &["kx1".into()].into(), &kinds), HashMap::from([
        (("testx".into(), "kx1".into()), vec![bad("idx1", At(10), "unreadable inputs"), unknown_outcome()]),
        (("testx".into(), "kx2".into()), second().1),
    ]));
    for (label, rows, builds, expected) in [
        ("ordered", vec![late(), other(), early()], Some(&sets), vec![("kx1", vec![first(), last()]), second()]),
        ("forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null), early()], Some(&sets), vec![("kx1", vec![first()])]),
        ("bogus", vec![early(), bogus(), late(), other()], Some(&sets),
            vec![("kx1", vec![first(), unknown_outcome(), last()]), second()]),
        ("blob", vec![row("idx8", a(), Int(10), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("kx1", vec![bad("idx8", At(10), "unreadable outcome")])]),
        ("two unreadable", vec![bogus(), row("idx8", a(), Int(30), Blob(vec![255]), Int(0), Int(0))], Some(&sets),
            vec![("kx1", vec![unknown_outcome(), damage()])]),
        ("missing output", vec![early(), row("idx0", a(), Int(20), pass(), Int(0), Int(0)), late()], Some(&sets),
            vec![("kx1", vec![first(), bad("idx0", At(20), "its output cannot be read"), last()])]),
        ("set error", vec![version(2)], Some(&sets), vec![("kx1", vec![bad("idx5", At(15), "unreadable tools")])]),
        ("missing versions", vec![without_versions()], Some(&HashMap::new()),
            vec![("kx1", vec![bad("idx1", At(10), "unreadable versions")])]),
        ("legacy row", vec![without_versions()], None, vec![("kx1", vec![first()])]),
        ("before retention", vec![version(3)], None, vec![("kx1", vec![read("idx5", 15, "pass", None)])]),
        ("build", vec![version(1)], Some(&sets), vec![("kx1", vec![read("idx5", 15, "pass", Some("b"))])]),
        ("between", vec![early(), unknown(Int(15)), other()], Some(&sets),
            vec![("kx1", vec![first(), keyless("idx4", At(15))]), second()]),
        ("older than newest", vec![early(), late(), unknown(Int(20))], Some(&sets), vec![("kx1", vec![first(), last()])]),
        ("tie", vec![unknown(Int(30)), late()], Some(&sets), vec![("kx1", vec![last(), keyless("idx4", At(30))])]),
        ("unknown time", vec![late(), other(), unknown(Null)], Some(&sets), vec![
            ("kx1", vec![last(), keyless("idx4", Unreadable)]),
            ("kx2", vec![read("idx3", 20, "pass", None), keyless("idx4", Unreadable)]),
        ]),
        ("only unreadable keys", vec![unknown(Int(30)), another(40)], Some(&sets),
            vec![("", vec![keyless("idx4", At(30)), keyless("idx9", At(40))])]),
        ("keyless tie", vec![another(30), unknown(Int(30)), row("idx1", Null, Int(10), pass(), Int(0), Int(0)), late()],
            Some(&sets), vec![("kx1", vec![last(), keyless("idx4", At(30)), keyless("idx9", At(30))])]),
        ("two newer", vec![early(), unknown(Int(20)), another(30)], Some(&sets),
            vec![("kx1", vec![first(), keyless("idx4", At(20)), keyless("idx9", At(30))])]),
        ("newer than damage", vec![damaged(), unknown(Int(40))], Some(&sets),
            vec![("kx1", vec![damage(), keyless("idx4", At(40))])]),
        ("damage sets cutoff", vec![early(), damaged(), unknown(Int(20))], Some(&sets), vec![("kx1", vec![first(), damage()])]),
        ("own and keyless errors", vec![unknown(Null), row("idx9", a(), Int(30), Null, Int(0), Int(0)),
            damaged(), row("idx7", a(), Null, Null, Int(0), Int(0))], Some(&sets),
            vec![("kx1", vec![damage(), bad("idx9", At(30), "unreadable outcome"),
                keyless("idx4", Unreadable), bad("idx7", Unreadable, "unreadable time")])]),
        ("only forgotten", vec![row("idx6", Null, Null, Null, Int(2), Null)], Some(&sets), vec![]),
    ] {
        let actual = observed_of("testx", &rows, builds, &outputs, &Default::default(), &kinds);
        let expected: HashMap<_, _> = expected.into_iter()
            .map(|(key, records)| ((String::from("testx"), String::from(key)), records)).collect();
        assert_eq!(actual, expected, "{label}");
    }
}
