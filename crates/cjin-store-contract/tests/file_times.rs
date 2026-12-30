// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_rows::{Row, WT};
use cjin_store::{FileTime, History, Observations, RegistrationIndex};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::collections::HashMap;
use support::{both, prune, run};

#[test]
fn file_times_of_returns_newest_per_requested_source_and_file() {
    for case in ["save_run", "save_runs", "save_runs_made_with", "save_runs_replacing", "file only"] {
        both(|store| {
            let first = [FileTime { source: "py:root", file: "tests/a.py", duration_ms: 42 }];
            let latest = [
                FileTime { source: "py:root", file: "tests/a.py", duration_ms: 0 },
                FileTime { source: "py:root", file: "tests/b.py", duration_ms: 9 },
                FileTime { source: "py:other", file: "tests/a.py", duration_ms: 11 },
            ];
            store.save_run(&run("old", "pass", &[]), &first).unwrap();
            match case {
                "save_run" => { store.save_run(&run("new", "pass", &[]), &latest).unwrap(); }
                "save_runs" => { store.save_runs(&[run("new", "pass", &[])], &latest).unwrap(); }
                "save_runs_made_with" => { store.save_runs_made_with(&[run("new", "pass", &[])], "py", "root", &[], &latest).unwrap(); }
                "save_runs_replacing" => { store.save_runs_replacing(&[run("new", "pass", &[])], "py", "root", &[], &[], &[], &latest).unwrap(); }
                _ => { assert!(store.save_runs(&[], &latest).unwrap().is_empty(), "{case}"); }
            }
            let requested = [
                ("py:root".into(), "tests/a.py".into()),
                ("py:root".into(), "tests/b.py".into()),
                ("py:other".into(), "tests/a.py".into()),
                ("py:root".into(), "absent.py".into()),
            ];
            assert_eq!(store.file_times_of(&requested).unwrap(), HashMap::from([
                (("py:root".into(), "tests/a.py".into()), 0),
                (("py:root".into(), "tests/b.py".into()), 9),
                (("py:other".into(), "tests/a.py".into()), 11),
            ]), "{case}");
            assert_eq!(store.file_times_of(&requested[..1]).unwrap(), HashMap::from([
                (("py:root".into(), "tests/a.py".into()), 0),
            ]), "{case}");
            assert!(store.file_times_of(&[]).unwrap().is_empty(), "{case}");
        });
    }
}

#[test]
fn prune_removes_file_times_without_a_listed_test() {
    for (case, tests) in [("empty listing", Vec::<String>::new()), ("unlinked source", vec!["py:tests/a.py::test_a".into()])] {
        both(|store| {
            let source = if case == "unlinked source" { "py:other" } else { "py:root" };
            let test_files: Vec<_> = tests.iter().map(|test| (test.clone(), "tests/a.py".into())).collect();
            store.save_inventory_needing(source, "listing", &[Row::new(WT, "tests/a.py", "hash")], &tests, &[], None, &test_files).unwrap();
            store.save_runs(&[], &[FileTime { source: "py:root", file: "tests/a.py", duration_ms: 42 }]).unwrap();
            let key = [(String::from("py:root"), String::from("tests/a.py"))];
            assert_eq!(store.file_times_of(&key).unwrap().get(&key[0]), Some(&42), "{case}");
            store.prune_all(&prune()).unwrap();
            assert!(store.file_times_of(&key).unwrap().is_empty(), "{case}");
        });
    }
}

#[test]
fn prune_keeps_only_the_latest_time_linked_by_a_listed_test() {
    support::both_handles_inspected(|open, _, sql| {
        let store = open();
        let rows = [Row::new(WT, "tests/a.py", "hash"), Row::new(WT, "tests/b.py", "hash")];
        store.save_inventory_needing("py:tests", "listing", &rows, &["py:tests/a.py::test_a".into()], &[], None,
            &[("py:tests/a.py::test_a".into(), "tests/a.py".into())]).unwrap();
        store.save_runs(&[], &[FileTime { source: "py:tests", file: "tests/a.py", duration_ms: 42 }]).unwrap();
        store.save_runs(&[], &[
            FileTime { source: "py:tests", file: "tests/a.py", duration_ms: 7 },
            FileTime { source: "py:tests", file: "tests/b.py", duration_ms: 9 },
        ]).unwrap();
        store.prune_all(&prune()).unwrap();
        let keys = [("py:tests".into(), "tests/a.py".into()), ("py:tests".into(), "tests/b.py".into())];
        assert_eq!(store.file_times_of(&keys).unwrap(), HashMap::from([(("py:tests".into(), "tests/a.py".into()), 7)]));
        if let Some(sql) = sql {
            assert_eq!(sql.query_row("SELECT count(*) FROM file_times", [], |row| row.get::<_, i64>(0)).unwrap(), 1);
        }
    });
}

#[test]
fn prune_keeps_file_times_for_runner_supplied_associations() {
    for (case, associated, kept) in [
        ("exact file", "tests/actual.rs", "tests/actual.rs"),
        ("folder with trailing slash", "tests/module/", "tests/module/child.rs"),
    ] {
        both(|store| {
            let test = "rs:tests/unrelated.rs::case".to_string();
            let test_files = vec![(test.clone(), associated.to_string())];
            store.save_inventory_needing("rs:root", "listing", &[], &[test], &[], None, &test_files).unwrap();
            let listings = store.inventories_of("rs:root").unwrap();
            assert_eq!(listings.len(), 1, "{case}");
            assert_eq!(listings[0].test_files, test_files, "{case}");
            store.save_runs(&[], &[
                FileTime { source: "rs:root", file: kept, duration_ms: 7 },
                FileTime { source: "rs:root", file: "tests/unrelated.rs", duration_ms: 9 },
                FileTime { source: "rs:root", file: "tests/module_other/child.rs", duration_ms: 11 },
            ]).unwrap();
            store.prune_all(&prune()).unwrap();
            let keys = [
                ("rs:root".into(), kept.into()),
                ("rs:root".into(), "tests/unrelated.rs".into()),
                ("rs:root".into(), "tests/module_other/child.rs".into()),
            ];
            assert_eq!(store.file_times_of(&keys).unwrap(), HashMap::from([(("rs:root".into(), kept.into()), 7)]), "{case}");
        });
    }
}

#[test]
fn a_rejected_file_time_rolls_back_the_run_and_other_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("CREATE TRIGGER refuse_file BEFORE INSERT ON file_times WHEN NEW.file='tests/b.py'
        BEGIN SELECT RAISE(ABORT, 'file refused'); END;").unwrap();
    let result = store.save_run(&run("new", "pass", &[]), &[
        FileTime { source: "py:tests", file: "tests/a.py", duration_ms: 7 },
        FileTime { source: "py:tests", file: "tests/b.py", duration_ms: 9 },
    ]);
    assert!(result.unwrap_err().contains("file refused"));
    drop(store);
    let reopened = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let keys = [("py:tests".into(), "tests/a.py".into()), ("py:tests".into(), "tests/b.py".into())];
    assert!(reopened.file_times_of(&keys).unwrap().is_empty());
    assert!(reopened.observations_of(&["a".into()]).unwrap().is_empty());
    assert!(reopened.registrations_of(&["a".into()]).unwrap().by_test.is_empty());
}

#[test]
fn file_times_of_passes_over_damage_and_save_writes_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let key = [(String::from("py:root"), String::from("tests/a.py"))];
    store.save_runs(&[], &[FileTime { source: "py:root", file: "tests/a.py", duration_ms: 42 }]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE file_times SET duration_ms=X'ff' WHERE source='py:root' AND file='tests/a.py'", []).unwrap(), 1);
    assert!(store.file_times_of(&key).unwrap().is_empty());
    assert!(store.file_times_of(&key).unwrap().is_empty());
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1);
    assert!(unread[0].name.contains("tests/a.py"));
    store.save_runs(&[], &[FileTime { source: "py:root", file: "tests/a.py", duration_ms: 7 }]).unwrap();
    assert_eq!(store.file_times_of(&key).unwrap().get(&key[0]), Some(&7));
    let (damaged, readable): (i64, i64) = sql.query_row(
        "SELECT count(*) FILTER (WHERE typeof(duration_ms)='blob'), count(*) FILTER (WHERE duration_ms=7) FROM file_times WHERE source='py:root' AND file='tests/a.py'",
        [], |row| Ok((row.get(0)?, row.get(1)?)),
    ).unwrap();
    assert_eq!((damaged, readable), (1, 1));
    assert_eq!(store.unread_calls().len(), 1);
    store.prune_all(&prune()).unwrap();
    assert_eq!(sql.query_row("SELECT count(*) FROM file_times", [], |row| row.get::<_, i64>(0)).unwrap(), 0);
}

#[test]
fn an_unreadable_serial_neither_hides_the_last_time_nor_reserves_the_next_serial() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let key = [(String::from("py:tests"), String::from("tests/a.py"))];
    let times = |duration_ms| [FileTime { source: "py:tests", file: "tests/a.py", duration_ms }];
    store.save_runs(&[], &times(17)).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE file_times SET serial=40", []).unwrap(), 1);
    store.save_runs(&[], &times(3)).unwrap();
    assert_eq!(sql.execute("UPDATE file_times SET serial=X'ff' WHERE serial=41 AND duration_ms=3", []).unwrap(), 1);
    assert_eq!(store.file_times_of(&key).unwrap().get(&key[0]), Some(&17));
    store.save_runs(&[], &times(9)).unwrap();
    assert_eq!(store.file_times_of(&key).unwrap().get(&key[0]), Some(&9));
    let serial: i64 = sql.query_row("SELECT serial FROM file_times WHERE duration_ms=9", [], |row| row.get(0)).unwrap();
    assert_eq!(serial, 41);
    assert_eq!(store.unread_calls().len(), 1);
}
