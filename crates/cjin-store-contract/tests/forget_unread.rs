// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::{clearing, DamagedRecord, Observations, RecordTime, Recorded, RegistrationIndex, UNREADABLE_INPUTS};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
mod support;
use store_memory::Damage;
use support::{both, damaged, run};

#[test]
fn forget_test_clears_only_errors_and_disputes() {
    for (case, records, keys, count) in [
        ("both keys hold and dispute", vec![("pass-key", "pass", false), ("error-key", "error", false)], vec!["pass-key", "error-key"], 2),
        ("only pass key holds", vec![("A", "pass", true), ("B", "error", true)], vec!["A"], 0),
        ("only error key holds", vec![("A", "pass", true), ("B", "error", false)], vec!["B"], 1),
        ("error and skip", vec![("k", "error", false), ("k", "skipped", true)], vec!["k"], 1),
        ("dispute and skip", vec![("k", "pass", false), ("k", "fail", false), ("k", "skipped", true)], vec!["k"], 2),
    ] {
        both(|store| {
            let saved: Vec<_> = records.iter().map(|(key, outcome, stays)| {
                (key, store.save_run(&run(key, outcome, &[]), &[]).unwrap(), stays)
            }).collect();
            let keys: Vec<String> = keys.iter().map(|key| (*key).to_string()).collect();
            assert_eq!(store.forget_test("a", &keys, None).unwrap(), count, "{case}");
            let history = store.observations_of(&["a".into()]).unwrap();
            for (key, id, stays) in saved {
                let found = history.get(&(String::from("a"), (*key).to_string())).is_some_and(|rows| {
                    rows.iter().any(|row| matches!(row, Recorded::Read(record) if record.id == id))
                });
                assert_eq!(found, *stays, "{case}: {key} {id}");
            }
        });
    }
}

#[test]
fn forget_test_ignores_a_forgotten_pass_when_a_later_fail_is_plain() {
    both(|store| {
        store.save_run(&run("k", "pass", &[]), &[]).unwrap();
        assert_eq!(store.clear_tests(&["a".into()]).unwrap(), 1);
        let failed = store.save_run(&run("k", "fail", &[]), &[]).unwrap();
        assert_eq!(store.forget_test("a", &["k".into()], None).unwrap(), 0);
        let history = store.observations_of(&["a".into()]).unwrap();
        assert!(matches!(&history[&("a".into(), "k".into())][..],
            [Recorded::Read(record)] if record.id == failed && record.outcome == "fail"));
        assert!(store.observation_of(&failed).unwrap().is_some());
        assert_eq!(store.output_for(&failed).unwrap().as_deref(), Some("log"));
    });
}

#[test]
fn forget_test_leaves_every_record_with_unreadable_inputs() {
    damaged("lost set", OpenMode::Write, |db| {
        let inputs = [cjin_rows::Row::new(cjin_rows::WT, "source", "one")];
        db.save_run(&run("k", "pass", &inputs), &[]).unwrap();
        db.save_run(&run("k", "fail", &inputs), &[]).unwrap();
        db.save_run(&run("k2", "pass", &[]), &[]).unwrap();
    }, &[Damage::SetGone { test: "a".into(), key: "k".into() }], |db| {
        assert_eq!(db.forget_test("a", &["k".into(), "k2".into()], None).unwrap(), 0);
        let seen = db.observations_of(&["a".into()]).unwrap();
        let [Recorded::Damaged(first), Recorded::Damaged(second)] = &seen[&("a".into(), "k".into())][..] else { panic!("k") };
        assert_ne!(first.id, second.id);
        assert!([first, second].iter().all(|record| record.reason == UNREADABLE_INPUTS));
        assert!(matches!(&seen[&("a".into(), "k2".into())][..], [Recorded::Read(record)] if record.outcome == "pass"));
        assert_eq!(db.registrations_of(&["a".into()]).unwrap().missing["a"]["k"], UNREADABLE_INPUTS);
    });
}

#[test]
fn a_key_whose_own_inputs_are_lost_keeps_its_unread_records_and_their_reasons() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let inputs = [cjin_rows::Row::new(cjin_rows::WT, "source", "one")];
    let older = db.save_run(&run("k", "error", &inputs), &[]).unwrap();
    let newer = db.save_run(&run("k", "error", &inputs), &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&older]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time=20, outcome='bogus' WHERE id=?1", [&newer]).unwrap(), 1);
    assert_eq!(sql.execute(
        "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2)",
        ["a", "k"],
    ).unwrap(), 1);
    let tests = ["a".into()];
    assert!(db.registrations_of(&tests).unwrap().unreadable_inputs["a"].contains("k"));
    let before = db.observations_of(&tests).unwrap();
    let seen = &before[&("a".into(), "k".into())];
    assert_eq!(seen, &vec![
        Recorded::Damaged(DamagedRecord { time: RecordTime::At(10), id: older, reason: UNREADABLE_INPUTS.into() }),
        Recorded::Damaged(DamagedRecord { time: RecordTime::At(20), id: newer, reason: "unknown outcome".into() }),
    ]);
    assert!(clearing(seen, true, |id| db.output_for(id)).unwrap().is_empty());
    assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 0);
    assert_eq!(db.observations_of(&tests).unwrap(), before);
}

#[test]
fn forget_test_never_clears_a_keyless_record() {
    for (case, keyless, keys, count, flags) in [
        ("only keyless", 2, vec!["".into()], 0, [0, 0]),
        ("beside a newer readable key", 1, vec!["".into(), "k".into()], 1, [0, 1]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let older = db.save_run(&run("old", "error", &[]), &[]).unwrap();
        let newer = db.save_run(&run("k", "error", &[]), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        for (id, time) in [(&older, 10), (&newer, 20)] {
            assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1, "{case}");
        }
        for id in [&older, &newer].into_iter().take(keyless) {
            assert_eq!(sql.execute("UPDATE observations SET key=X'ff' WHERE id=?1", [id]).unwrap(), 1, "{case}");
        }
        assert_eq!(db.forget_test("a", &keys, None).unwrap(), count, "{case}");
        for (id, expected) in [older, newer].into_iter().zip(flags) {
            let forgotten: i64 = sql.query_row("SELECT forgotten FROM observations WHERE id=?1", [&id], |row| row.get(0)).unwrap();
            assert_eq!(forgotten, expected, "{case}: {id}");
        }
    }
}

#[test]
fn forget_test_leaves_unreadable_records_and_clears_readable_records() {
    let bad_time = "UPDATE observations SET time='never' WHERE id=?1";
    for (case, damage, expected_type, expected_value, newer_outcome, newer_forgotten) in [
        ("unreadable time", bad_time, "integer", "0", "pass", 0),
        ("unreadable time, newer error", bad_time, "integer", "0", "error", 1),
        ("unreadable versions", "UPDATE observations SET versions='bad' WHERE id=?1", "integer", "0", "pass", 0),
        ("no version set", "UPDATE observations SET versions=-1 WHERE id=?1", "integer", "0", "pass", 0),
        ("no cjin pair", "UPDATE observations SET versions=42 WHERE id=?1", "integer", "0", "pass", 0),
        ("unknown outcome", "UPDATE observations SET outcome='bogus' WHERE id=?1", "integer", "0", "pass", 0),
        ("text forgotten flag", "UPDATE observations SET forgotten='no' WHERE id=?1", "text", "no", "pass", 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let older = db.save_run(&run("k", "pass", &[]), &[]).unwrap();
        let newer = db.save_run(&run("k", newer_outcome, &[]), &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=1 WHERE id=?1", [&older]).unwrap(), 1, "{case}");
        assert_eq!(sql.execute("UPDATE observations SET time=2 WHERE id=?1", [&newer]).unwrap(), 1, "{case}");
        if case == "no cjin pair" {
            sql.execute("INSERT INTO version_sets(id, runner, tools) VALUES(42, '', '[]')", []).unwrap();
        }
        assert_eq!(sql.execute(damage, [&older]).unwrap(), 1, "{case}");
        db.forget_test("a", &["k".into()], None).unwrap();
        let actual: (String, String) = sql.query_row(
            "SELECT typeof(forgotten), CAST(forgotten AS TEXT) FROM observations WHERE id=?1", [&older],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).unwrap();
        assert_eq!(actual, (expected_type.into(), expected_value.into()), "{case}: older");
        let forgotten: i64 = sql.query_row("SELECT forgotten FROM observations WHERE id=?1", [&newer], |row| row.get(0)).unwrap();
        assert_eq!(forgotten, newer_forgotten, "{case}: newer");
    }
}
