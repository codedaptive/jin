// codechi:test rit
use cjin_rows::{Row, GROUP, WT};
use cjin_store::Invocation;
mod support;
use support::{both, run};
#[test]
fn registration_and_reverse_index() {
    both(|db| {
        let rows = [Row::new(WT, "x", "h"), Row::new(GROUP, "g", "v")];
        let members = [Row::new(WT, "y", "h")];
        let mut saved = run("k", "pass", &rows);
        saved.group = Some(("g", "v", &members));
        db.save_run(&saved).unwrap();
        assert_eq!(db.groups_of(&[("g".into(), "v".into())]).unwrap()[&("g".into(), "v".into())], members);
        assert!(db.groups_of(&[("g".into(), "other".into())]).unwrap().is_empty());
        assert_eq!(cjin_store::groups_for(db, &rows).unwrap().len(), 1);
        assert_eq!(db.registrations_of(&["a".into()]).unwrap().duration_ms["a"], 42);
        assert_eq!(db.rows_of("a", "k").unwrap().len(), 2);
        let readers = [("a".to_string(), "k".to_string())].into();
        for path in ["x", "y"] {
            assert_eq!(db.tests_for_paths(path, Some("h")).unwrap(), readers);
            assert!(db.tests_for_paths(path, Some("wrong")).unwrap().is_empty());
        }
    })
}
#[test]
fn inventories_are_scoped_by_source() {
    both(|db| {
        let rows = [Row::new(WT, "file", "v")];
        db.save_inventory("src", "key", &rows, &["a".into()], &["skip".into()]).unwrap();
        assert!(db.inventories_of("other").unwrap().is_empty());
        let inv = db.inventories_of("src").unwrap().pop().unwrap();
        assert_eq!(inv.key, "key");
        assert_eq!(inv.rows, rows);
        assert_eq!(inv.tests, ["a"]);
        assert_eq!(inv.ignored, ["skip"]);
    })
}
#[test]
fn feedback_replaces_and_findings_append() {
    both(|db| {
        use cjin_store::Finding;
        let tests = ["test".into()];
        let entries: Vec<_> = ["old", "new"].into_iter().flat_map(|message| [
            Finding::Feedback { kind: "slow", tests: &tests, message: message.into() },
            Finding::Event { kind: "error", test: "test", files: vec![], message: message.into() },
        ]).collect();
        db.save_findings(&entries).unwrap();
        let found = db.findings().unwrap();
        assert_eq!(found.len(), 3);
        assert!(found.contains(&("slow".into(), "new".into())));
        assert!(!found.contains(&("slow".into(), "old".into())));
        db.save_invocation(&Invocation {
            caller: "c",
            kind: "prove",
            reason: "",
            picked: 1,
            answered: 0,
            ran: 1,
            refused: 0,
            seconds: 1,
        })
        .unwrap();
    })
}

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
    db.save_inventory("p:sample", "listing", &rows, &[saved.test.into()], &[]).unwrap();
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

#[test]
fn readers_are_found_by_the_kind_of_row_they_recorded() {
    both(|db| {
        let rows = [Row::new(cjin_rows::STAT, "new.py", "-"), Row::new(cjin_rows::LIST, "suite", "names"), Row::new(WT, "x", "h")];
        db.save_run(&run("k", "pass", &rows)).unwrap();
        let readers: std::collections::BTreeSet<_> = [("a".to_string(), "k".to_string())].into();
        assert_eq!(db.readers(cjin_rows::STAT, "new.py").unwrap(), readers);
        assert_eq!(db.readers(cjin_rows::LIST, "suite").unwrap(), readers);
        assert_eq!(db.readers(WT, "x").unwrap(), readers);
        assert!(db.readers(WT, "new.py").unwrap().is_empty());
        assert!(db.tests_for_paths("new.py", None).unwrap().is_empty());
    })
}
