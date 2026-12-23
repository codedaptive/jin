// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Deadline, History, Inventories, Invocation, Observations, Paths, RegistrationIndex, SavedRun, Store};
use store_memory::Memory;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::Duration;
use support::{both, prune, run};

#[test]
fn pruning_sweeps_unreferenced_input_rows_and_row_hashes() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("INSERT INTO input_rows VALUES (999999,'wt','orphan','h');
        INSERT INTO row_hashes VALUES ('wt','orphan','h');
        INSERT OR IGNORE INTO row_hashes VALUES ('wt','kept','h');
        INSERT INTO paths VALUES ('wt','kept','h','a','k');").unwrap();
    store.prune(&prune()).unwrap();
    for (table, name, expected) in [("input_rows", "kept", 1), ("input_rows", "orphan", 0),
        ("row_hashes", "kept", 1), ("row_hashes", "orphan", 0)] {
        let count: i64 = sql.query_row(&format!("SELECT count(*) FROM {table} WHERE name=?1"), [name], |r| r.get(0)).unwrap();
        assert_eq!(count, expected, "{table} {name}");
    }
    assert_eq!(store.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}

#[test]
fn pruning_resumes_sweeping_more_than_one_chunk_of_input_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for id in 1_000_000..1_000_450 {
        sql.execute("INSERT INTO input_rows VALUES (?1,'wt','orphan','h')", [id]).unwrap();
    }
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='orphan'", [], |r| r.get(0)).unwrap(), 450);
    let budgeted = open_store(dir.path(), "proof", OpenMode::Write).unwrap()
        .with_deadline(Deadline::new(Duration::ZERO));
    budgeted.prune(&prune()).unwrap();
    let cursor = || sql.query_row::<i64, _, _>("SELECT count(*) FROM prune_cursor", [], |r| r.get(0)).unwrap();
    assert_eq!(cursor(), 1);
    for _ in 0..100 {
        if cursor() == 0 { break; }
        store.prune(&prune()).unwrap();
    }
    assert_eq!(cursor(), 0);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='orphan'", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='kept'", [], |r| r.get(0)).unwrap(), 1);
    assert_eq!(store.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}

#[test]
fn pruning_empties_legacy_blocks_without_reimporting_them() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("INSERT INTO input_blocks VALUES (0, ?1)", ["[[\"wt\",\"orphan\",\"h\"]]"]).unwrap();
    store.prune(&prune()).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_blocks", [], |r| r.get(0)).unwrap(), 0);
    drop(store);
    let reopened = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='orphan'", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(reopened.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}

#[test]
fn pruning_sweeps_only_unreached_legacy_groups() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(GROUP, "input", "h")])).unwrap();
    store.save_inventory("py", "listing", &[Row::new(WT, "inventory", "v")], &[], &[]).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for name in ["input", "path", "registration", "inventory", "parent", "child", "orphan"] {
        sql.execute("INSERT INTO groups VALUES (?1,'h','wt','member','v')", [name]).unwrap();
    }
    sql.execute_batch("INSERT INTO paths VALUES ('group','path','h','a','k');
        INSERT INTO registration_rows VALUES ('a','k','group','registration','h');
        INSERT INTO inventory_rows VALUES ('py','listing','group','inventory','h');
        INSERT INTO paths VALUES ('group','parent','h','a','k');
        INSERT INTO groups VALUES ('parent','h','group','child','h');").unwrap();
    store.prune(&prune()).unwrap();
    for (name, expected) in [("input", 1), ("path", 1), ("registration", 1), ("inventory", 1),
        ("parent", 2), ("child", 1), ("orphan", 0)] {
        let count: i64 = sql.query_row("SELECT count(*) FROM groups WHERE name=?1", [name], |r| r.get(0)).unwrap();
        assert_eq!(count, expected, "{name}");
    }
}

#[test]
fn every_prune_drops_legacy_rows_of_a_linked_group_and_reads_its_members_through_the_link_database_only_as_memory_keeps_no_legacy_groups() {
    type PruneCall = (&'static str, fn(&dyn Store));
    let prunes: [PruneCall; 3] = [
        ("prune", |s| s.prune(&prune()).unwrap()),
        ("prune_all", |s| { s.prune_all(&prune()).unwrap(); }),
        ("prune_after_stop", |s| s.prune_after_stop(&prune()).unwrap()),
    ];
    for (entry, run_prune) in prunes {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let members = [Row::new(WT, "member", "m")];
        let rows = [Row::new(WT, "module", "one"), Row::new(GROUP, "g", "v")];
        store.save_run(&SavedRun { group: Some(("g", "v", &members)), ..run("k", "pass", &rows) }).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        let count = |query: &str| sql.query_row::<i64, _, _>(query, [], |r| r.get(0)).unwrap();
        assert_eq!(count("SELECT count(*) FROM input_links WHERE scope='group' AND owner='g' AND key='v'"), 1, "{entry}");
        sql.execute_batch("INSERT INTO groups VALUES ('g','v','wt','legacy','l');
            INSERT INTO groups VALUES ('g','v','wt','older','o');").unwrap();
        run_prune(&store);
        assert_eq!(count("SELECT count(*) FROM groups WHERE name='g' AND hash='v'"), 0, "{entry}");
        assert_eq!(store.groups_of(&[("g".into(), "v".into())]).unwrap()[&("g".into(), "v".into())], members, "{entry}");
    }
}

#[test]
fn pruning_removes_programs_only_for_tests_without_registrations() {
    both(|store| {
        store.save_run(&run("k", "pass", &[])).unwrap();
        store.learn_program("a", "kept").unwrap();
        store.learn_program("orphan", "removed").unwrap();
        store.prune(&prune()).unwrap();
        assert_eq!(store.programs("a").unwrap(), ["kept".into()].into());
        assert!(store.programs("orphan").unwrap().is_empty());
    });
}

#[test]
fn pruning_preserves_pending_and_feedback_but_discards_old_events() {
    let check = |store: &dyn Store, sql: Option<&Connection>| {
        store.save_finding("error", "a", &[], "old event").unwrap();
        store.save_pending("a", "waiting", &[]).unwrap();
        store.save_feedback("per_case", &["a".into()], "feedback").unwrap();
        if let Some(sql) = sql {
            sql.execute("UPDATE findings SET time=1 WHERE kind='error'", []).unwrap();
        }
        for _ in 0..25 {
            store.save_invocation(&Invocation { caller: "caller", kind: "prove", reason: "", picked: 0,
                answered: 0, ran: 0, refused: 0, seconds: 0 }).unwrap();
        }
        store.prune(&prune()).unwrap();
        assert!(store.pending_of(&["a".into()]).unwrap().contains_key("a"));
        let findings = store.findings().unwrap();
        assert!(findings.contains(&("per_case".into(), "feedback".into())));
        assert!(!findings.contains(&("error".into(), "old event".into())));
    };
    check(&Memory::default(), None);
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    check(&db, Some(&sql));
}

#[test]
fn pruning_keeps_only_the_newest_twenty_invocations() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    for i in 1..=25 {
        store.save_invocation(&Invocation { caller: "caller", kind: "prove", reason: "", picked: i,
            answered: 0, ran: 0, refused: 0, seconds: 0 }).unwrap();
    }
    store.prune(&prune()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let mut query = sql.prepare("SELECT picked FROM invocations ORDER BY id").unwrap();
    let kept: Vec<i64> = query.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    assert_eq!(kept, (6..=25).collect::<Vec<_>>());
}
