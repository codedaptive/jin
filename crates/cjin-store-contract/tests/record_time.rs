// codechi:test zit
use ccsrv_db::OpenMode;
use cjin_store::{counted, Counted, History, Observation, Observations, RecordTime, Recorded, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
mod support;
use support::{prune, read, run};
use store_memory::Memory;

#[test]
fn observations_report_readable_times_on_both_stores() {
    let dir = tempfile::tempdir().unwrap();
    let memory = Memory::default();
    let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for (case, db, connection) in [("memory", &memory as &dyn Store, None), ("database", &database as &dyn Store, Some(&sql))] {
        let mut times = Vec::new();
        for (key, outcome) in [("first", "pass"), ("second", "fail")] {
            let id = db.save_run(&run(key, outcome, &[])).unwrap();
            let all = db.observations_of(&["a".into()]).unwrap();
            let observations = read(&all[&("a".into(), key.into())]);
            assert_eq!(observations.len(), 1, "{case}: {key}");
            let observation = &observations[0];
            assert_eq!(observation.id, id, "{case}: {key}");
            let RecordTime::At(time) = observation.time else { panic!("{case}: {key}: unreadable time") };
            times.push(time);
            assert_eq!(db.observation_of(&id).unwrap().unwrap().time, observation.time, "{case}: {key}");
            if let Some(connection) = connection {
                let stored: i64 = connection.query_row("SELECT time FROM observations WHERE id=?1", [&id], |row| row.get(0)).unwrap();
                assert_eq!(time, stored, "{case}: {key}");
            }
        }
    }
}

#[test]
fn damaged_database_observations_name_each_record() {
    for (case, statement, expected) in [
        ("unreadable time", "UPDATE observations SET time='never' WHERE id=?1", "unreadable time"),
        ("unknown outcome", "UPDATE observations SET time=5000, outcome='unknown' WHERE id=?1", "unknown outcome"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
        let first = db.save_run(&run("key", "pass", &[])).unwrap();
        let id = db.save_run(&run("key", "pass", &[])).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=1, outcome='bad' WHERE id=?1", [&first]).unwrap(), 1);
        assert_eq!(sql.execute(statement, [&id]).unwrap(), 1, "{case}");
        let seen = db.observations_of(&["a".into()]).unwrap();
        let unread: Vec<_> = seen[&("a".into(), "key".into())].iter().map(|record| match record {
            Recorded::Damaged(damaged) => (damaged.id.clone(), damaged.reason.clone()),
            Recorded::Read(row) => panic!("{case}: readable {row:?}"),
        }).collect();
        assert_eq!(unread, [(first, "unknown outcome".into()), (id.clone(), expected.into())], "{case}");
        if case == "unreadable time" {
            assert_eq!(db.observation_of(&id).unwrap().unwrap().time, RecordTime::Unreadable, "{case}");
        }
    }
}

#[test]
fn prune_keeps_output_of_pass_with_unreadable_time() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let mut older = run("older", "pass", &[]);
    older.output = "older output";
    let older_id = db.save_run(&older).unwrap();
    let mut newer = run("newer", "pass", &[]);
    newer.output = "newer output";
    let newer_id = db.save_run(&newer).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE registrations SET time=1 WHERE test='a' AND key='older'", []).unwrap(), 1, "older registration");
    assert_eq!(sql.execute("UPDATE registrations SET time=2 WHERE test='a' AND key='newer'", []).unwrap(), 1, "newer registration");
    assert_eq!(sql.execute("UPDATE observations SET time=1 WHERE id=?1", params![older_id]).unwrap(), 1, "older pass");
    assert_eq!(sql.execute("UPDATE observations SET time='never' WHERE id=?1", params![newer_id]).unwrap(), 1, "unreadable pass");
    db.prune(&prune()).unwrap();
    assert_eq!(db.output_for(&newer_id).unwrap().as_deref(), Some("newer output"), "unreadable pass keeps output");
}

#[test]
fn counted_treats_unreadable_times_as_tied() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let ids = db.save_runs(&[run("k", "fail", &[]), run("k", "fail", &[])]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for id in &ids {
        assert_eq!(sql.execute("UPDATE observations SET time='never' WHERE id=?1", [id]).unwrap(), 1);
    }
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [&ids[1]]).unwrap(), 1);
    let rows: Vec<_> = ids.iter().map(|id| {
        let stored = db.observation_of(id).unwrap().unwrap();
        assert_eq!(stored.time, RecordTime::Unreadable);
        Observation { id: stored.id, time: stored.time, outcome: "fail".into(), cjin: None, reason: None }
    }).collect();
    for (case, seen) in [
        ("kept then damaged", vec![&rows[0], &rows[1]]),
        ("damaged then kept", vec![&rows[1], &rows[0]]),
    ] {
        assert_eq!(counted(seen, |id| db.output_for(id)),
            Ok(Counted::Missing(vec![(ids[1].clone(), "its output cannot be read".into())])), "{case}");
    }
}

#[test]
fn forget_test_leaves_older_unreadable_output() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let mut older = run("k", "error", &[]);
    older.output = "old";
    let older_id = db.save_run(&older).unwrap();
    let mut newer = run("k", "pass", &[]);
    newer.output = "new";
    let newer_id = db.save_run(&newer).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=1 WHERE id=?1", [&older_id]).unwrap(), 1, "older time");
    assert_eq!(sql.execute("UPDATE observations SET time=2 WHERE id=?1", [&newer_id]).unwrap(), 1, "newer time");
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [&older_id]).unwrap(), 1, "damage older output");
    let before = db.observations_of(&["a".into()]).unwrap();
    let rows = &before[&("a".into(), "k".into())];
    assert!(matches!(rows.as_slice(), [Recorded::Damaged(older), Recorded::Read(newer)]
        if older.id == older_id && older.reason == "its output cannot be read" && newer.id == newer_id),
        "both records before forget: {rows:?}");
    assert_eq!(db.forget_test("a", &["k".into()], None).unwrap(), 0);
    let after = db.observations_of(&["a".into()]).unwrap();
    let remaining = &after[&("a".into(), "k".into())];
    assert!(matches!(remaining.as_slice(), [Recorded::Damaged(older), Recorded::Read(newer)]
        if older.id == older_id && older.reason == "its output cannot be read" && newer.id == newer_id),
        "unreadable error and undisputed pass remain: {remaining:?}");
}
