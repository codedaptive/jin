// codechi:test validation
use cjin_rows::{Row, WT};
#[path = "../support/mod.rs"]
#[allow(dead_code)]
mod support;
mod unsettled_among_timing;
mod two_worktrees;
use support::run;

#[test]
fn show_and_proven_read_a_b4bba42e_store_without_migration() {
    use cjin_store::{Inventories, Observations};
    use cjin_store_db::{open_store, store_path};
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("jin.toml");
    std::fs::write(&config, "levels=['zut','zit','rit']\n[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']").unwrap();
    let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
    let id = repo.id.as_deref().expect("Jin's own repository has a commit, so open_repo gives an id");
    let db = open_store(dir.path(), id, id, ccsrv_db::OpenMode::Write).unwrap();
    let hash = cjin_rows::blob_id(&std::fs::read(repo.top.join("Cargo.toml")).unwrap());
    let rows = [Row::new(WT, "Cargo.toml", hash)];
    let mut saved = run("k", "pass", &rows);
    saved.test = "p:sample/t.py::one";
    db.save_inventory_needing("p:sample", "listing", &rows, &[saved.test.into()], &[], None, &[(saved.test.into(), "sample/t.py".into())]).unwrap();
    db.save_run(&saved, &[]).unwrap();
    drop(db);

    let path = store_path(dir.path(), id);
    let sql = "DROP TABLE IF EXISTS imports; DROP TABLE last_faults; DROP TABLE crate_builds; DROP TABLE test_programs;";
    rusqlite::Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let binary = std::env::var_os("CJIN_BIN").expect("set CJIN_BIN to the release cjin");
    for (args, exit, expected) in [(&["show"][..], 0, ""), (&["proven", "--level", "zut"], 1, "not proven: repo zut has no receipt")] {
        let out = std::process::Command::new(&binary)
            .env("CJIN_CONFIG", &config)
            .env("CJIN_STATE_DIR", dir.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains(expected), "{out:?}");
    }
    let sql = "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('imports','last_faults','crate_builds','test_programs')";
    let count: i64 = rusqlite::Connection::open(path).unwrap().query_row(sql, [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn a_reader_open_during_prune_all_neither_faults_nor_latches_and_releases_the_lock() {
    use cjin_store::{History, Observations};
    use cjin_store_db::{open_store, store_path};
    use rusqlite::Connection;
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", ccsrv_db::OpenMode::Write).unwrap();
    for key in ["k1", "k2", "k3", "k4", "k5", "k6", "k7"] {
        db.save_run(&run(key, "pass", &[]), &[]).unwrap();
    }
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("BEGIN").unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM observations", [], |r| r.get(0)).unwrap(), 7);
    let removed = db.prune_all(&support::prune()).unwrap();
    sql.execute_batch("ROLLBACK").unwrap();
    assert_eq!((removed.results, removed.outputs), (5, 6));
    db.start_call(&support::start(1, 1, "/work")).unwrap();
    assert!(db.hold_answered(&[], &[], &[]).is_ok());
    assert_eq!((removed.vacuumed, &removed.vacuum_error), (true, &None));
    let lock = std::fs::OpenOptions::new().write(true).create(true).truncate(false)
        .open(cjin_store_db::store_path(dir.path(), "proof").with_extension("prune-lock")).unwrap();
    lock.try_lock().unwrap();
}
