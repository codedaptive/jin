// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_store::{History, Observations, Recorded, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
use support::{both, both_with_damage, run};

#[test]
fn observations_of_preserves_each_keys_duration() {
    for (case, older, newer) in [
        ("unmeasured then measured zero", None, Some(0)),
        ("measured then unmeasured", Some(42), None),
        ("measured values", Some(42), Some(17)),
    ] {
        both_with_damage(|store, _, tick| {
            store.save_run(&SavedRun { duration_ms: older, ..run("old", "pass", &[]) }, &[]).unwrap();
            tick();
            store.save_run(&SavedRun { duration_ms: newer, ..run("new", "pass", &[]) }, &[]).unwrap();
            let history = store.observations_of(&["a".into()]).unwrap();
            for (key, expected) in [("old", older), ("new", newer)] {
                let rows = &history[&(String::from("a"), key.into())];
                assert_eq!(rows.len(), 1, "{case}: {key}");
                let Recorded::Read(observation) = &rows[0] else { panic!("{case}: {key} missing") };
                assert_eq!(observation.duration_ms, expected, "{case}: {key}");
            }
            assert_eq!(store.registrations_of(&["a".into()]).unwrap().duration_ms.get("a"), Some(&newer), "{case}");
        });
    }
}

#[test]
fn registrations_of_distinguishes_unmeasured_from_a_newest_tie() {
    for (case, duration) in [("unmeasured", None), ("zero", Some(0)), ("measured", Some(42))] {
        both(|store| {
            store.save_run(&SavedRun { duration_ms: duration, ..run("single", "pass", &[]) }, &[]).unwrap();
            let found = store.registrations_of(&["a".into()]).unwrap();
            assert_eq!(found.duration_ms.get("a"), Some(&duration), "{case}");
            assert!(found.by_test.get("a").is_some_and(|keys| keys.contains_key("single")), "{case}");
            assert_eq!(found.latest_key["a"].usable(), Some("single"), "{case}");
        });
    }
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let runs = [
        SavedRun { duration_ms: None, ..run("one", "pass", &[]) },
        SavedRun { duration_ms: Some(0), ..run("two", "pass", &[]) },
    ];
    let memory = Memory::default();
    memory.save_runs(&runs, &[]).unwrap();
    assert_eq!(memory.tie_latest_runs("a").unwrap(), 2);
    store.save_runs(&runs, &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let durations: Vec<(String, Option<i64>, Option<i64>)> = sql.prepare(
        "SELECT key, registrations.duration_ms, observations.duration_ms
         FROM registrations JOIN observations USING (test, key) WHERE test='a' ORDER BY key"
    ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(durations, [("one".into(), None, None), ("two".into(), Some(0), Some(0))]);
    assert_eq!(sql.execute("UPDATE registrations SET time=100 WHERE test='a'", []).unwrap(), 2);
    assert_eq!(sql.execute("UPDATE observations SET time=100 WHERE test='a'", []).unwrap(), 2);
    let stores: [(&str, &dyn RegistrationIndex); 2] = [("memory", &memory), ("database", &store)];
    let tests = ["a".into()];
    for (case, index) in stores {
        let found = index.registrations_of(&tests).unwrap();
        assert!(!found.missing.contains_key("a"), "{case}: both keys are usable");
        assert!(!index.latest_keys(&tests).unwrap().contains_key("a"), "{case}: no newest key");
        assert!(!found.by_test.contains_key("a"), "{case}: tied newest keys answer nothing");
        assert!(!found.latest_key.contains_key("a"), "{case}: tied newest keys have no unique answer");
        assert!(!found.duration_ms.contains_key("a"), "{case}: tied newest keys have no duration");
    }
}

#[test]
fn unreadable_duration_is_a_missing_record() {
    for (case, table) in [("registration", "registrations"), ("observation", "observations")] {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
        let id = store.save_run(&SavedRun { duration_ms: Some(42), ..run("k", "pass", &[]) }, &[]).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let statement = format!("UPDATE {table} SET duration_ms=X'ff' WHERE test='a'");
        assert_eq!(sql.execute(&statement, []).unwrap(), 1, "{case}");
        if table == "registrations" {
            let found = store.registrations_of(&["a".into()]).unwrap();
            assert!(!found.by_test.get("a").is_some_and(|keys| keys.contains_key("k")), "{case}");
            assert!(found.missing.get("a").is_some_and(|keys| keys.contains_key("k")), "{case}");
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 1, "{case}");
            assert_eq!(unread[0].name, "a", "{case}");
            assert!(unread[0].reason.contains("duration"), "{case}");
        } else {
            let history = store.observations_of(&["a".into()]).unwrap();
            let rows = &history[&(String::from("a"), String::from("k"))];
            assert!(matches!(&rows[..], [Recorded::Damaged(row)] if row.id == id && row.reason.contains("duration")), "{case}");
        }
    }
}
