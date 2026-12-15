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
        assert_eq!(db.all_groups().unwrap()[&("g".into(), "v".into())], members);
        assert_eq!(db.all_registrations().unwrap().duration_ms["a"], 42);
        assert_eq!(db.rows_of("a", "k").unwrap().len(), 2);
        assert!(db.changed_registrations(&|r| r.hash.clone()).unwrap().is_empty());
        let changed = db.changed_registrations(&|_| "-".into()).unwrap();
        assert_eq!(changed.len(), 1);
        for path in ["x", "y"] {
            assert_eq!(db.tests_for_paths(path, Some("h")).unwrap(), changed);
            assert!(db.tests_for_paths(path, Some("wrong")).unwrap().is_empty());
        }
    })
}
#[test]
fn inventory_and_platform_are_scoped() {
    both(|db| {
        let rows = [Row::new(WT, "file", "v")];
        db.save_inventory("src", "key", &rows, &["a".into()], &["skip".into()]).unwrap();
        assert!(db.inventories_of("other").unwrap().is_empty());
        let inv = db.inventories_of("src").unwrap().pop().unwrap();
        assert_eq!(inv.key, "key");
        assert_eq!(inv.rows, rows);
        assert_eq!(inv.tests, ["a"]);
        assert_eq!(inv.ignored, ["skip"]);
        db.set_recorded("p", 1).unwrap();
        assert!(db.is_recorded("p").unwrap());
        assert!(!db.is_recorded("q").unwrap());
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
fn import_feedback_replaces_only_the_same_registration_and_never_becomes_an_input() {
    both(|db| {
        let rows = [Row::new(WT, "t", "hash")];
        let edges = [("t".to_owned(), "a".to_owned())];
        for key in ["first", "second"] {
            let mut saved = run(key, "pass", &rows);
            saved.imports = &edges;
            db.save_run(&saved).unwrap();
        }
        db.save_run(&run("second", "pass", &rows)).unwrap();
        let registrations = db.all_registrations().unwrap();
        assert_eq!(registrations.latest_key["a"], "second");
        assert!(db.imports_for(&[("a", &registrations.latest_key["a"])]).unwrap().is_empty());
        assert_eq!(db.imports_for(&[("a", "first")]).unwrap()["a"], edges);
        assert_eq!(db.rows_of("a", "first").unwrap(), rows);
        db.changed_registrations(&|row| {
            assert_eq!(row, &rows[0]);
            row.hash.clone()
        })
        .unwrap();
    })
}

#[test]
fn feedback_reads_only_the_requested_test_and_key() {
    both(|db| {
        for (test, key) in [("a", "old"), ("a", "latest"), ("b", "latest")] {
            let edges = [(test.to_owned(), key.to_owned())];
            let mut saved = run(key, "pass", &[]);
            saved.test = test;
            saved.imports = &edges;
            db.save_run(&saved).unwrap();
        }
        let imports = db.imports_for(&[("a", "latest")]).unwrap();
        assert_eq!(imports.len(), 1);
        assert_eq!(imports["a"], [("a".into(), "latest".into())]);
    });
}

#[test]
fn show_and_proven_read_a_b4bba42e_store_without_migration() {
    use cjin_store::{Inventories, Observations};
    use cjin_store_db::{open_store, store_path};
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("jin.toml");
    std::fs::write(&config, "[[runner]]\nname='p'\nkind='pytest'\nroots=['sample']").unwrap();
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

    // All newer tables must remain absent on a read-only open.
    let path = store_path(dir.path(), id);
    let sql = "DROP TABLE imports; DROP TABLE last_faults; DROP TABLE crate_builds; DROP TABLE test_programs;";
    rusqlite::Connection::open(&path).unwrap().execute_batch(sql).unwrap();
    let binary = std::env::var_os("CJIN_BIN").expect("set CJIN_BIN to the release cjin");
    for (verb, expected) in [("show", saved.test), ("proven", "proven: 1 tests pass.")] {
        let out = std::process::Command::new(&binary)
            .env("CJIN_CONFIG", &config)
            .env("CJIN_STATE_DIR", dir.path())
            .arg(verb)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains(expected), "{out:?}");
    }
    let sql = "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('imports','last_faults','crate_builds','test_programs')";
    let count: i64 = rusqlite::Connection::open(path).unwrap().query_row(sql, [], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
}
