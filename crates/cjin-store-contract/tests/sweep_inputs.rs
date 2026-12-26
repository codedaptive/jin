// codechi:test zit
mod support;
use ccsrv_db::OpenMode;
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Deadline, History, Inventories, Invocation, Observations, Paths, RegistrationIndex, SavedRun, Store};
use store_memory::Memory;
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use support::{both, prune, run, start};

type GroupCase<'a> = (Vec<(&'a str, Vec<Row>)>, Vec<Row>, bool, Vec<&'a str>);

#[test]
fn pruning_removes_dead_group_link_sharing_a_kept_result_set() {
    let check = |store: &dyn Store| {
        let rows = [Row::new(WT, "member", "v")];
        store.save_run(&SavedRun { group: Some(("dead", "h", &rows)), ..run("k", "pass", &rows) }).unwrap();
        store.prune(&prune()).unwrap();
        assert!(store.groups_of(&[("dead".into(), "h".into())]).unwrap().is_empty());
        assert_eq!(store.rows_of("a", "k").unwrap(), rows);
    };
    both(check);
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    check(&store);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count: i64 = sql.query_row(
        "SELECT count(*) FROM input_links WHERE scope='group' AND owner='dead' AND key='h'",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn built_from_ignores_legacy_rows_shadowed_by_group_link_database_only_as_memory_keeps_no_legacy_groups() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let rows = [Row::new(GROUP, "g", "v")];
    let members = [Row::new(WT, "member", "m")];
    store.save_run(&SavedRun { group: Some(("g", "v", &members)), ..run("k", "pass", &rows) }).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("INSERT INTO groups VALUES ('g','v','wt','legacy','l')", []).unwrap();
    assert!(store.built_from(WT, "legacy", None).unwrap().is_empty());
    assert_eq!(store.built_from(WT, "member", None).unwrap(), [("a".into(), "k".into())].into());
}

#[test]
fn pruning_sweeps_unreferenced_input_rows_and_row_hashes() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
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
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for id in 1_000_000..1_000_450 {
        sql.execute("INSERT INTO input_rows VALUES (?1,'wt','orphan','h')", [id]).unwrap();
    }
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='orphan'", [], |r| r.get(0)).unwrap(), 450);
    let budgeted = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap()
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
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("INSERT INTO input_blocks VALUES (0, ?1)", ["[[\"wt\",\"orphan\",\"h\"]]"]).unwrap();
    store.prune(&prune()).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_blocks", [], |r| r.get(0)).unwrap(), 0);
    drop(store);
    let reopened = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_rows WHERE name='orphan'", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(reopened.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}

#[test]
fn pruning_sweeps_only_unreached_legacy_groups() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(GROUP, "input", "h")])).unwrap();
    store.save_inventory_needing("py", "listing", &[Row::new(WT, "inventory", "v")], &[], &[], None).unwrap();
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
    for (name, expected) in [("input", 1), ("path", 1), ("registration", 0), ("inventory", 0),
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
        let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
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
    let check = |store: &dyn Store, age: &dyn Fn()| {
        store.save_finding("error", "a", &[], "old event").unwrap();
        store.save_pending("a", "waiting", &[]).unwrap();
        store.save_feedback("per_case", &["a".into()], "feedback").unwrap();
        age();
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
    let memory = Memory::default();
    check(&memory, &|| memory.age_findings("error", 1));
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    check(&db, &|| {
        sql.execute("UPDATE findings SET time=1 WHERE kind='error'", []).unwrap();
    });
}

#[test]
fn a_first_call_keeps_its_own_reason_through_its_own_prune() {
    both(|store| {
        let now_ms = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        store.start_call(&start(std::process::id(), now_ms, "/work")).unwrap();
        store.save_finding("full run", "", &[], "because reason").unwrap();
        std::thread::sleep(Duration::from_millis(5));
        store.save_invocation(&Invocation { caller: "caller", kind: "prove", reason: "", picked: 0,
            answered: 0, ran: 0, refused: 0, seconds: 0 }).unwrap();
        store.prune(&prune()).unwrap();
        let findings = store.findings().unwrap();
        assert!(findings.contains(&("full run".into(), "because reason".into())), "{findings:?}");
        store.close_call(None).unwrap();
    });
}

#[test]
fn a_running_call_keeps_findings_it_saved_before_a_later_call_saved_its_row() {
    support::both_handles_inspected(|open, _, _| {
        let a = open();
        let now_a = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        a.start_call(&start(std::process::id(), now_a, "/a")).unwrap();
        a.save_finding("full run", "", &[], "running reason").unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let b = open();
        let now_b = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        b.start_call(&start(std::process::id(), now_b, "/b")).unwrap();
        b.save_invocation(&Invocation { caller: "caller", kind: "prove", reason: "", picked: 0,
            answered: 0, ran: 0, refused: 0, seconds: 0 }).unwrap();
        b.close_call(None).unwrap();
        a.prune(&prune()).unwrap();
        let findings = a.findings().unwrap();
        assert!(findings.contains(&("full run".into(), "running reason".into())), "{findings:?}");
        a.close_call(None).unwrap();
    });
}

#[test]
fn the_oldest_kept_call_keeps_findings_it_saved_before_its_row() {
    both(|store| {
        let invocation = Invocation { caller: "caller", kind: "prove", reason: "", picked: 0,
            answered: 0, ran: 0, refused: 0, seconds: 0 };
        store.save_invocation(&invocation).unwrap();
        std::thread::sleep(Duration::from_millis(2));
        let now_ms = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        store.start_call(&start(std::process::id(), now_ms, "/work")).unwrap();
        store.save_finding("error", "a", &[], "oldest kept").unwrap();
        std::thread::sleep(Duration::from_millis(5));
        store.save_invocation(&invocation).unwrap();
        store.close_call(None).unwrap();
        for _ in 0..19 {
            store.save_invocation(&invocation).unwrap();
        }
        store.prune(&prune()).unwrap();
        let findings = store.findings().unwrap();
        assert!(findings.contains(&("error".into(), "oldest kept".into())), "{findings:?}");
    });
}

#[test]
fn pruning_keeps_only_the_newest_twenty_invocations() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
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

fn plant_set(sql: &Connection, position: i64, row: Row) -> String {
    let members = serde_json::to_string(&vec![usize::try_from(position).unwrap()]).unwrap();
    let digest = cjin_rows::program_hash(members.as_bytes());
    sql.execute("INSERT INTO input_rows VALUES (?1,?2,?3,?4)",
        rusqlite::params![position, row.kind, row.name, row.hash]).unwrap();
    sql.execute("INSERT INTO input_sets VALUES (?1,?2)", rusqlite::params![digest, members]).unwrap();
    sql.execute("INSERT INTO input_members VALUES (?1,?2)", rusqlite::params![digest, position]).unwrap();
    digest
}

#[test]
fn pruning_removes_unlinked_input_sets_and_their_groups() {
    both(|store| {
        let old = [("compiler".into(), "1".into())];
        let current = [("compiler".into(), "2".into())];
        let rows = [Row::new(GROUP, "discarded", "h")];
        let members = [Row::new(WT, "member", "v")];
        store.save_runs_made_with(&[SavedRun { group: Some(("discarded", "h", &members)),
            ..run("old", "pass", &rows) }], "cargo", "crates/a", &old).unwrap();
        for key in ["new1", "new2", "new3", "new4"] {
            store.save_runs_made_with(&[run(key, "pass", &[Row::new(WT, key, key)])], "cargo", "crates/a", &current).unwrap();
        }
        assert_eq!(store.groups_of(&[("discarded".into(), "h".into())]).unwrap()[&("discarded".into(), "h".into())], members);
        store.prune(&cjin_store::Prune { versions: vec![(("cargo".into(), "crates/a".into()), current.to_vec())], ..prune() }).unwrap();
        assert_eq!(store.rows_of("a", "old").unwrap(), Vec::<Row>::new());
        assert!(store.groups_of(&[("discarded".into(), "h".into())]).unwrap().is_empty());
    });

    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    plant_set(&sql, 1_000_000, Row::new(WT, "orphan", "h"));
    plant_set(&sql, 1_000_001, Row::new(GROUP, "orphan-group", "h"));
    let child = plant_set(&sql, 1_000_002, Row::new(WT, "child", "h"));
    sql.execute("INSERT INTO input_links VALUES ('group','orphan-group','h',?1)", [&child]).unwrap();
    let stale = plant_set(&sql, 1_000_003, Row::new(WT, "stale-child", "h"));
    sql.execute("INSERT INTO input_links VALUES ('group','stale','h',?1)", [&stale]).unwrap();
    let count = |table: &str| sql.query_row::<i64, _, _>(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
    assert_eq!(count("input_sets"), 5);
    assert_eq!(count("input_members"), 5);
    store.prune(&prune()).unwrap();
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_links WHERE scope='group' AND owner='stale' AND key='h'", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(count("input_sets"), 1);
    assert_eq!(count("input_members"), 1);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_links WHERE scope='group' AND owner='orphan-group'", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(store.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}

#[test]
fn pruning_keeps_input_sets_named_by_results_listings_and_groups() {
    let check = |store: &dyn Store, sql: Option<&Connection>| {
        let rows = [Row::new(WT, "result", "r"), Row::new(GROUP, "g", "h")];
        let members = [Row::new(WT, "member", "m")];
        store.save_run(&SavedRun { group: Some(("g", "h", &members)), ..run("k", "pass", &rows) }).unwrap();
        store.save_inventory_needing("py", "listing", &[Row::new(WT, "inventory", "i")], &["test".into()], &[], None).unwrap();
        if let Some(sql) = sql {
            let position: i64 = sql.query_row("SELECT position FROM input_rows WHERE kind='group' AND name='g' AND hash='h'", [], |r| r.get(0)).unwrap();
            let members = serde_json::to_string(&vec![usize::try_from(position).unwrap()]).unwrap();
            let digest = cjin_rows::program_hash(members.as_bytes());
            sql.execute("INSERT INTO input_sets VALUES (?1,?2)", rusqlite::params![digest, members]).unwrap();
            sql.execute("INSERT INTO input_members VALUES (?1,?2)", rusqlite::params![digest, position]).unwrap();
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_sets", [], |r| r.get(0)).unwrap(), 4);
        }
        store.prune(&prune()).unwrap();
        if let Some(sql) = sql {
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_links WHERE scope='group' AND owner='g' AND key='h'", [], |r| r.get(0)).unwrap(), 1);
        }
        assert_eq!(store.rows_of("a", "k").unwrap(), [Row::new(WT, "result", "r"), Row::new(GROUP, "g", "h")]);
        assert_eq!(store.groups_of(&[("g".into(), "h".into())]).unwrap()[&("g".into(), "h".into())], [Row::new(WT, "member", "m")]);
        let inventories = store.inventories_of("py").unwrap();
        assert_eq!(inventories.len(), 1);
        assert_eq!(inventories[0].key, "listing");
        assert_eq!(inventories[0].rows, [Row::new(WT, "inventory", "i")]);
        assert_eq!(inventories[0].tests, ["test"]);
        assert!(inventories[0].ignored.is_empty());
        if let Some(sql) = sql {
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_sets", [], |r| r.get(0)).unwrap(), 3);
        }
    };
    both(|store| check(store, None));
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    check(&store, Some(&sql));
}

#[test]
fn pruning_keeps_groups_only_where_a_reader_reaches_a_legacy_row() {
    let mut failed = Vec::new();
    for (case, insert, kept) in [
        ("path", "INSERT INTO paths VALUES ('group','legacy','h','a','k')", true),
        ("shadowed registration", "INSERT INTO registration_rows VALUES ('a','k','group','legacy','h')", false),
        ("direct registration", "INSERT INTO registration_rows VALUES ('b','other','group','legacy','h')", true),
        ("missing inventory", "INSERT INTO inventory_rows VALUES ('py','listing','group','legacy','h')", false),
        ("direct inventory", "INSERT INTO inventory_rows VALUES ('py','listing','group','legacy','h');
            INSERT INTO inventory VALUES ('py','listing','[[\"test\"],[]]',1)", true),
        ("shadowed inventory", "INSERT INTO inventory_rows VALUES ('py','listing','group','legacy','h');
            INSERT INTO inventory VALUES ('py','listing','[[\"test\"],[]]',1);
            INSERT INTO input_links SELECT 'inventory','py','listing',digest FROM input_links
                WHERE scope='test' AND owner='a' AND key='k'", false),
        ("no legacy row", "", false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            let group = plant_set(&sql, 1_000_000, Row::new(WT, "member", "h"));
            sql.execute("INSERT INTO input_links VALUES ('group','legacy','h',?1)", [&group]).unwrap();
            let orphan = plant_set(&sql, 1_000_001, Row::new(GROUP, "legacy", "h"));
            sql.execute_batch(insert).unwrap();
            store.prune(&prune()).unwrap();
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_sets WHERE digest=?1", [&orphan], |r| r.get(0)).unwrap(), 0, "{case}");
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_links WHERE scope='group' AND owner='legacy' AND key='h'", [], |r| r.get(0)).unwrap(), i64::from(kept), "{case}");
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_sets WHERE digest=?1", [&group], |r| r.get(0)).unwrap(), i64::from(kept), "{case}");
            let groups = store.groups_of(&[("legacy".into(), "h".into())]).unwrap();
            let expected = kept.then(|| vec![Row::new(WT, "member", "h")]);
            assert_eq!(groups.get(&("legacy".into(), "h".into())), expected.as_ref(), "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert_eq!(failed, Vec::<&str>::new(), "legacy input rows failed");
}

#[test]
fn pruning_keeps_only_groups_reached_from_kept_results() {
    let mut failed = Vec::new();
    for case in ["result", "linked group", "transitive", "own link", "cycle", "same prune chain", "same prune chain without child"] {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = Memory::default();
                let database = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                let member = Row::new(WT, "member", "v");
                let a = Row::new(GROUP, "a", "h");
                let b = Row::new(GROUP, "b", "h");
                let c = Row::new(GROUP, "c", "h");
                let (groups, roots, discard, kept): GroupCase = match case {
                    "result" => (vec![("a", vec![member.clone()])], vec![a.clone()], false, vec!["a"]),
                    "linked group" => (vec![("a", vec![b.clone()]), ("b", vec![member.clone()])],
                        vec![a.clone()], false, vec!["a", "b"]),
                    "transitive" => (vec![("a", vec![b.clone()]), ("b", vec![c.clone()]), ("c", vec![member.clone()])],
                        vec![a.clone()], false, vec!["a", "b", "c"]),
                    "own link" => (vec![("a", vec![member.clone()])], vec![], false, vec![]),
                    "cycle" => (vec![("a", vec![b.clone()]), ("b", vec![a.clone()])], vec![a.clone()], true, vec![]),
                    "same prune chain" | "same prune chain without child" => (vec![("a", vec![c.clone()]), ("c", vec![member.clone()])],
                        vec![a.clone()], true, vec![]),
                    _ => unreachable!(),
                };
                for (name, members) in &groups {
                    store.save_run(&SavedRun { test: "seed", group: Some((name, "h", members)),
                        ..run(name, "pass", &[]) }).unwrap();
                }
                let old = [("compiler".into(), "1".into())];
                let current = [("compiler".into(), "2".into())];
                store.save_runs_made_with(&[run("root", "pass", &roots)], "cargo", "crates/a", &old).unwrap();
                if case == "same prune chain" {
                    store.save_runs_made_with(&[run("z-child", "pass", std::slice::from_ref(&c))], "cargo", "crates/a", &old).unwrap();
                }
                if discard {
                    for key in ["new1", "new2", "new3", "new4"] {
                        store.save_runs_made_with(&[run(key, "pass", &[Row::new(WT, key, key)])], "cargo", "crates/a", &current).unwrap();
                    }
                }
                let versions = if discard { current.to_vec() } else { old.to_vec() };
                store.prune(&cjin_store::Prune { versions: vec![(("cargo".into(), "crates/a".into()), versions)], ..prune() }).unwrap();
                assert_eq!(store.rows_of("a", "root").unwrap(), if discard { vec![] } else { roots }, "{case} {backend}");
                for (name, members) in &groups {
                    let found = store.groups_of(&[(name.to_string(), "h".into())]).unwrap();
                    let expected = if kept.contains(name) { Some(members) } else { None };
                    assert_eq!(found.get(&(name.to_string(), "h".into())), expected, "{case} {backend}: {name}");
                }
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    assert_eq!(failed, Vec::<String>::new(), "group reachability cases failed");
}

#[test]
fn pruning_drops_legacy_groups_without_a_readable_reference() {
    let mut failed = Vec::new();
    for case in ["bare input row", "missing test set", "missing inventory set", "same prune legacy chain"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            if case == "same prune legacy chain" {
                let old = [("compiler".into(), "1".into())];
                let current = [("compiler".into(), "2".into())];
                store.save_runs_made_with(&[run("old", "pass", &[Row::new(GROUP, "z-parent", "h")])], "cargo", "crates/a", &old).unwrap();
                for key in ["new1", "new2", "new3", "new4"] {
                    store.save_runs_made_with(&[run(key, "pass", &[Row::new(WT, key, key)])], "cargo", "crates/a", &current).unwrap();
                }
                let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
                sql.execute_batch("INSERT INTO groups VALUES ('z-parent','h','group','a-child','h');
                    INSERT INTO groups VALUES ('a-child','h','wt','member','v');").unwrap();
                store.prune(&cjin_store::Prune { versions: vec![(("cargo".into(), "crates/a".into()), current.to_vec())], ..prune() }).unwrap();
                assert_eq!(store.rows_of("a", "old").unwrap(), Vec::<Row>::new(), "{case}");
                for name in ["z-parent", "a-child"] {
                    assert!(store.groups_of(&[(name.into(), "h".into())]).unwrap().is_empty(), "{case}: {name}");
                }
                return;
            }
            store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
            if case == "missing inventory set" {
                store.save_inventory_needing("py", "listing", &[Row::new(WT, "listed", "h")], &[], &[], None).unwrap();
            }
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            sql.execute("INSERT INTO groups VALUES ('legacy','h','wt','member','v')", []).unwrap();
            match case {
                "bare input row" => sql.execute_batch("INSERT INTO input_rows VALUES (1000000,'group','legacy','h');
                    INSERT INTO input_members VALUES ('missing-set',1000000);").unwrap(),
                "missing test set" => sql.execute_batch("INSERT INTO registration_rows VALUES ('a','k','group','legacy','h');
                    UPDATE input_links SET digest='missing-set' WHERE scope='test' AND owner='a' AND key='k';").unwrap(),
                "missing inventory set" => sql.execute_batch("INSERT INTO inventory_rows VALUES ('py','listing','group','legacy','h');
                    UPDATE input_links SET digest='missing-set' WHERE scope='inventory' AND owner='py' AND key='listing';").unwrap(),
                _ => unreachable!(),
            }
            store.prune(&prune()).unwrap();
            assert_eq!(store.groups_of(&[("legacy".into(), "h".into())]).unwrap().get(&("legacy".into(), "h".into())), None, "{case}");
            assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM groups WHERE name='legacy' AND hash='h'", [], |r| r.get(0)).unwrap(), 0, "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert_eq!(failed, Vec::<&str>::new(), "unreadable legacy references failed");
}

#[test]
fn relisting_replaces_earlier_format_inventory_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("INSERT INTO inventory VALUES ('py','listing','[[\"old\"],[]]',1);
        INSERT INTO inventory_rows VALUES ('py','listing','wt','old','h');").unwrap();
    let rows = [Row::new(WT, "new", "v")];
    store.save_inventory_needing("py", "listing", &rows, &["new-test".into()], &[], None).unwrap();
    let listings = store.inventories_of("py").unwrap();
    assert_eq!(listings.len(), 1);
    assert_eq!(listings[0].key, "listing");
    assert_eq!(listings[0].rows, rows);
    assert_eq!(listings[0].tests, ["new-test"]);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM inventory_rows WHERE source='py' AND key='listing'", [], |r| r.get(0)).unwrap(), 0);
}

#[test]
fn pruning_resumes_orphan_sets_and_group_cascades_after_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.save_run(&run("k", "pass", &[Row::new(WT, "kept", "h")])).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    for position in 1_000_000..1_000_450 {
        plant_set(&sql, position, Row::new(WT, "orphan", "h"));
    }
    plant_set(&sql, 1_000_450, Row::new(GROUP, "first", "h"));
    let middle = plant_set(&sql, 1_000_451, Row::new(GROUP, "second", "h"));
    let last = plant_set(&sql, 1_000_452, Row::new(WT, "child", "h"));
    sql.execute("INSERT INTO input_links VALUES ('group','first','h',?1)", [&middle]).unwrap();
    sql.execute("INSERT INTO input_links VALUES ('group','second','h',?1)", [&last]).unwrap();
    let count = |table: &str| sql.query_row::<i64, _, _>(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap();
    assert_eq!(count("input_sets"), 454);
    assert_eq!(count("input_members"), 454);
    let budgeted = || open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap().with_deadline(Deadline::new(Duration::ZERO));
    budgeted().prune(&prune()).unwrap();
    assert_eq!(count("prune_cursor"), 1);
    for _ in 0..100 {
        if count("prune_cursor") == 0 { break; }
        budgeted().prune(&prune()).unwrap();
    }
    assert_eq!(count("prune_cursor"), 0);
    assert_eq!(count("input_sets"), 1);
    assert_eq!(count("input_members"), 1);
    assert_eq!(sql.query_row::<i64, _, _>("SELECT count(*) FROM input_links WHERE scope='group' AND owner IN ('first','second')", [], |r| r.get(0)).unwrap(), 0);
    assert_eq!(store.rows_of("a", "k").unwrap(), [Row::new(WT, "kept", "h")]);
}
