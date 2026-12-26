// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_store::{Observations, Observed, Prune, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;
use support::{both, both_built, prune, read, run};

#[test]
fn saved_runs_read_back_the_open_build() {
    let failed = std::cell::RefCell::new(Vec::new());
    for (build, expected) in [(Some("cjin 2.0.15 (0123456789ab)"), Some("cjin 2.0.15 (0123456789ab)")), (None, None)] {
        let backend = std::cell::Cell::new("memory");
        both_built(build, |store| {
            for (key, method, tools) in [
                ("plain", "plain", vec![]),
                ("empty", "made", vec![]),
                ("tools", "made", vec![("rustc".into(), "1".into())]),
                ("replacing", "replacing", vec![]),
            ] {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let runs = [run(key, "pass", &[])];
                    match method {
                        "plain" => store.save_runs(&runs).unwrap(),
                        "made" => store.save_runs_made_with(&runs, "cargo", ".", &tools).unwrap(),
                        _ => store.save_runs_replacing(&runs, "cargo", ".", &tools, &[("a".into(), vec![key.into()])], &[]).unwrap(),
                    };
                    let observed = store.observations_of(&["a".into()]).unwrap();
                    let rows = read(&observed[&("a".into(), key.into())]);
                    assert_eq!(rows.len(), 1, "{build:?} {key}");
                    assert_eq!(rows[0].cjin.as_deref(), expected, "{build:?} {key}");
                }));
                if result.is_err() { failed.borrow_mut().push(format!("{} {build:?} {key}", backend.get())); }
            }
            backend.set("database");
        });
    }
    assert!(failed.borrow().is_empty(), "failed rows: {:?}", failed.borrow());
}

#[test]
fn different_builds_do_not_age_out_results_with_the_same_tools() {
    for backend in ["memory", "database"] {
        let dir = tempfile::tempdir().unwrap();
        let memory = Memory::default();
        let first: Box<dyn Store> = match backend {
            "memory" => Box::new(memory.reopen().with_build(Some("cjin A".into()))),
            _ => Box::new(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_build(Some("cjin A".into()))),
        };
        let tools = vec![("rustc".into(), "1".into())];
        let older = first.save_runs_made_with(&[run("k", "pass", &[])], "cargo", ".", &tools).unwrap().remove(0);
        drop(first);
        let second: Box<dyn Store> = match backend {
            "memory" => Box::new(memory.reopen().with_build(Some("cjin B".into()))),
            _ => Box::new(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_build(Some("cjin B".into()))),
        };
        let newer = second.save_runs_made_with(&[run("k", "fail", &[])], "cargo", ".", &tools).unwrap().remove(0);
        second.prune(&Prune { versions: vec![(("cargo".into(), ".".into()), tools)], ..prune() }).unwrap();
        for id in [&older, &newer] {
            assert!(second.observation_of(id).unwrap().is_some(), "{backend} {id}");
        }
        let observed = second.observations_of(&["a".into()]).unwrap();
        let rows = read(&observed[&("a".into(), "k".into())]);
        for (id, expected) in [(&older, "cjin A"), (&newer, "cjin B")] {
            assert_eq!(rows.iter().find(|row| &row.id == id).unwrap().cjin.as_deref(), Some(expected), "{backend}");
        }
    }
}

#[test]
fn a_runnerless_save_records_no_build() {
    let failed = std::cell::RefCell::new(Vec::new());
    let backend = std::cell::Cell::new("memory");
    both(|store| {
        for (key, tools, expected) in [
            ("runnerless-cjin", vec![("cjin".into(), "cjin 0.0.1 (old)".into())], None),
            ("no-build", vec![("rustc".into(), "1".into())], None),
        ] {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.save_runs_made_with(&[run(key, "pass", &[])], "", ".", &tools).unwrap();
                let observed = store.observations_of(&["a".into()]).unwrap();
                let rows = read(&observed[&("a".into(), key.into())]);
                assert_eq!(rows.len(), 1, "{} {key}", backend.get());
                assert_eq!(rows[0].cjin.as_deref(), expected, "{} {key}", backend.get());
            }));
            if result.is_err() { failed.borrow_mut().push(format!("{} {key}", backend.get())); }
        }
        backend.set("database");
    });
    assert!(failed.borrow().is_empty(), "failed rows: {:?}", failed.borrow());
}

#[test]
fn writing_open_upgrades_a_version_17_store_and_preserves_runs() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let old = db.save_run(&run("old", "pass", &[])).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=17 WHERE kit_id='ccjin'; ALTER TABLE observations DROP COLUMN build;").unwrap();
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_build(Some("cjin new".into()));
    let new = db.save_run(&run("new", "pass", &[])).unwrap();
    let observed = db.observations_of(&["a".into()]).unwrap();
    for (key, id, expected) in [("old", old, None), ("new", new, Some("cjin new"))] {
        let rows = read(&observed[&("a".into(), key.into())]);
        assert_eq!(rows.len(), 1, "{key}");
        assert_eq!(rows[0].id, id, "{key}");
        assert_eq!(rows[0].cjin.as_deref(), expected, "{key}");
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap();
    assert_eq!(version, support::VERSION);
}

#[test]
fn read_only_open_leaves_version_17_unchanged_and_reads_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("old", "pass", &[])).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=17 WHERE kit_id='ccjin'; ALTER TABLE observations DROP COLUMN build;").unwrap();
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", OpenMode::ReadOnly).unwrap();
    let observed = db.observations_of(&["a".into()]).unwrap();
    let rows = read(&observed[&("a".into(), "old".into())]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
    assert_eq!(rows[0].cjin, None);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap();
    assert_eq!(version, 17);
}

#[test]
fn unreadable_build_makes_the_record_missing() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("k", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET build=X'ff' WHERE id=?1", [&id]).unwrap(), 1);
    let observed = db.observations_of(&["a".into()]).unwrap();
    let Observed::Missing(missing) = &observed[&("a".into(), "k".into())] else { panic!("unreadable build must make the record missing") };
    assert_eq!(missing.unread.len(), 1);
    assert_eq!(missing.unread[0].0, id);
}

#[test]
fn null_build_without_versions_reads_as_a_whole_result() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let id = db.save_run(&run("k", "pass", &[])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET build=NULL, versions=0 WHERE id=?1", [&id]).unwrap(), 1);
    let observed = db.observations_of(&["a".into()]).unwrap();
    let rows = read(&observed[&("a".into(), "k".into())]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, id);
    assert_eq!(rows[0].cjin, None);
}
