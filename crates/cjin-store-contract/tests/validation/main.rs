// codechi:test validation
use cjin_rows::{Row, WT};
#[path = "../support/mod.rs"]
#[allow(dead_code)]
mod support;
use support::run;

#[test]
fn show_and_proven_read_a_b4bba42e_store_without_migration() {
    use cjin_store::{Inventories, Observations};
    use cjin_store_db::{open_store, store_path};
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("jin.toml");
    std::fs::write(&config, "levels=['zut','zit','rit']\n[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']").unwrap();
    let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
    let id = &repo.id;
    let db = open_store(dir.path(), id, ccsrv_db::OpenMode::Write).unwrap();
    let hash = cjin_rows::blob_id(&std::fs::read(repo.top.join("Cargo.toml")).unwrap());
    let rows = [Row::new(WT, "Cargo.toml", hash)];
    let mut saved = run("k", "pass", &rows);
    saved.test = "p:sample/t.py::one";
    db.save_inventory_needing("p:sample", "listing", &rows, &[saved.test.into()], &[], None).unwrap();
    db.save_run(&saved).unwrap();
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
