// codechi:test zit
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{BuildReads, History, ReadOnlyRefusal, Receipt, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{prune, run, start};

type Save = fn(&dyn Store, &[Row]) -> Result<(), String>;

const SAVES: [(&str, Save); 4] = [
    ("save_pending", |store, rows| store.save_pending("a", "waiting", rows)),
    ("save_feedback", |store, _| store.save_feedback("slow", &["t".into()], "msg")),
    ("save_build_reads", |store, rows| store.save_build_reads("unit", "artifact", rows)),
    ("save_inventory_needing", |store, rows| store.save_inventory_needing("src", "key", rows, &["t".into()], &[], None, &[("t".into(), "tests/t.py".into())])),
];

const STAMPS: [(&str, &str); 4] = [
    ("SELECT CAST(time AS TEXT) FROM findings WHERE kind='pending' AND test='a'", "1"),
    ("SELECT CAST(time AS TEXT) FROM findings WHERE kind='slow'", "1"),
    ("SELECT time FROM crate_builds WHERE unit='unit' AND artifact='artifact'", "2000-01-01T00:00:00Z"),
    ("SELECT CAST(time AS TEXT) FROM inventory WHERE source='src' AND key='key'", "1"),
];

#[test]
fn a_repeat_save_opens_one_call_record() {
    let mut failed = Vec::new();
    for (case, save) in SAVES {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = store_memory::Memory::default();
                let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                let rows = [Row::new(WT, "file", "hash")];
                save(store, &rows).unwrap();
                assert!(store.unclosed_calls().unwrap().is_empty(), "{case} {backend}: before start");
                store.start_call(&start(7, 70, "/work/first")).unwrap();
                save(store, &rows).unwrap();
                assert_eq!(store.unclosed_calls().unwrap().len(), 1, "{case} {backend}");
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    for (case, expected) in [
        ("repeat run", 1), ("repeat receipt", 1), ("empty runs", 0), ("replace without runs", 1),
    ] {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = store_memory::Memory::default();
                let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                let receipt = Receipt::new("node".into(), "zut".into(), "code".into(),
                    Default::default(), Default::default(), vec![], vec![]).unwrap();
                let seeded = match case {
                    "repeat run" | "replace without runs" => Some(store.save_run(&run("guard-key", "fail", &[]), &[]).unwrap()),
                    "repeat receipt" => { store.save_receipt(&receipt).unwrap(); None },
                    _ => None,
                };
                assert!(store.unclosed_calls().unwrap().is_empty(), "{case} {backend}: before start");
                store.start_call(&start(7, 70, "/work/first")).unwrap();
                match case {
                    "repeat run" => { store.save_run(&run("guard-key", "fail", &[]), &[]).unwrap(); },
                    "repeat receipt" => { store.save_receipt(&receipt).unwrap(); },
                    "empty runs" => { store.save_runs(&[], &[]).unwrap(); },
                    "replace without runs" => {
                        store.save_runs_replacing(&[], "cargo", "crates/a", &[],
                            &[("a".into(), vec!["guard-key".into()])], &[], &[]).unwrap();
                        assert!(store.observation_of(seeded.as_deref().unwrap()).unwrap().is_none(), "{case} {backend}: forgotten");
                    },
                    _ => unreachable!(),
                }
                assert_eq!(store.unclosed_calls().unwrap().len(), expected, "{case} {backend}");
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    assert!(failed.is_empty(), "call recording cases failed: {failed:?}");
}

#[test]
fn a_repeat_save_moves_the_stored_stamp() {
    let assert_later = |case: &str, stamp: &str, before: &str| {
        if case == "save_build_reads" {
            assert!(stamp > before, "{case}: stamp {stamp} must be later than {before}");
        } else {
            assert!(stamp.parse::<i64>().unwrap() > before.parse::<i64>().unwrap(),
                "{case}: stamp {stamp} must be later than {before}");
        }
    };
    let mut failed = Vec::new();
    for ((case, save), (query, aged)) in SAVES.into_iter().zip(STAMPS) {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let rows = [Row::new(WT, "file", "hash")];
            for (_, seed) in SAVES { seed(&store, &rows).unwrap(); }
            drop(store);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute("UPDATE findings SET time=1", []).unwrap(), 2);
            assert_eq!(sql.execute("UPDATE inventory SET time=1", []).unwrap(), 1);
            assert_eq!(sql.execute("UPDATE crate_builds SET time='2000-01-01T00:00:00Z'", []).unwrap(), 1);
            assert_eq!(sql.execute("INSERT INTO inventory_rows (source, key, kind, name, hash) VALUES ('src', 'key', 'wt', 'old', 'h')", []).unwrap(), 1);
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            save(&store, &rows).unwrap();
            let stamp: String = sql.query_row(query, [], |row| row.get(0)).unwrap();
            let legacy: i64 = sql.query_row("SELECT COUNT(*) FROM inventory_rows WHERE source='src' AND key='key'", [], |row| row.get(0)).unwrap();
            assert_eq!(legacy, if case == "save_inventory_needing" { 0 } else { 1 }, "{case}: legacy inventory rows");
            assert_later(case, &stamp, aged);
        });
        if result.is_err() { failed.push(format!("{case}: aged")); }
    }
    for ((case, save), (query, _)) in SAVES.into_iter().zip(STAMPS) {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            let rows = [Row::new(WT, "file", "hash")];
            save(&store, &rows).unwrap();
            let before: String = sql.query_row(query, [], |row| row.get(0)).unwrap();
            save(&store, &rows).unwrap();
            let stamp: String = sql.query_row(query, [], |row| row.get(0)).unwrap();
            assert_later(case, &stamp, &before);
        });
        if result.is_err() { failed.push(format!("{case}: immediate")); }
    }
    assert!(failed.is_empty(), "stamp cases failed: {failed:?}");
}

#[test]
fn a_listing_saved_again_ranks_newest() {
    let mut failed = Vec::new();
    for backend in ["memory", "database"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let memory = store_memory::Memory::default();
            let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let store: &dyn Store = if backend == "memory" { &memory } else { &database };
            for key in ["k1", "k2", "k3", "k4"] {
                store.save_inventory_needing("a", key, &[Row::new(WT, "file", key)], &[], &[], None, &[]).unwrap();
            }
            store.save_inventory_needing("a", "k1", &[Row::new(WT, "file", "k1")], &[], &[], None, &[]).unwrap();
            store.prune_all(&prune()).unwrap();
            let mut keys: Vec<_> = store.inventories_of("a").unwrap().into_iter().map(|row| row.key).collect();
            keys.sort();
            assert_eq!(keys, ["k1", "k4"], "{backend}");
        });
        if result.is_err() { failed.push(backend); }
    }
    assert!(failed.is_empty(), "listing ranking cases failed: {failed:?}");
}

#[test]
fn a_build_saved_again_is_kept_by_its_new_time() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let rows = [Row::new(WT, "file", "hash")];
    store.save_build_reads("unit", "artifact", &rows).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(sql.execute("UPDATE crate_builds SET time='2000-01-01T00:00:00Z' WHERE unit='unit' AND artifact='artifact'", []).unwrap(), 1);
    store.save_build_reads("unit", "artifact", &rows).unwrap();
    store.prune_all(&prune()).unwrap();
    assert_eq!(store.build_reads("unit", "artifact").unwrap(), Some(rows.to_vec()));
}

#[test]
fn a_repeated_feedback_moves_to_the_end_of_the_findings() {
    let mut failed = Vec::new();
    for case in ["feedback", "event"] {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = store_memory::Memory::default();
                let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                store.save_feedback("slow", &["a".into()], "first a").unwrap();
                if case == "feedback" {
                    store.save_feedback("slow", &["b".into()], "b").unwrap();
                    store.save_feedback("slow", &["a".into()], "first a").unwrap();
                    assert_eq!(store.findings().unwrap(), [("slow".into(), "b".into()), ("slow".into(), "first a".into())], "{case} {backend}");
                } else {
                    store.save_feedback("slow", &["a".into()], "first a").unwrap();
                    store.save_feedback("slow", &["a".into()], "first a").unwrap();
                    store.save_finding("error", "t", &[], "later event").unwrap();
                    assert_eq!(store.findings().unwrap(), [("slow".into(), "first a".into()), ("error".into(), "later event".into())], "{case} {backend}");
                }
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    assert!(failed.is_empty(), "feedback ordering cases failed: {failed:?}");
}

#[test]
fn a_read_only_open_refuses_each_repeat_save() {
    let mut failed = Vec::new();
    for (case, save) in SAVES {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let path = store_path(dir.path(), "proof");
            let rows = [Row::new(WT, "file", "hash")];
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            for (_, seed) in SAVES { seed(&store, &rows).unwrap(); }
            drop(store);
            let sql = Connection::open(&path).unwrap();
            sql.execute_batch("UPDATE findings SET time=1; UPDATE crate_builds SET time='2000-01-01T00:00:00Z'; UPDATE inventory SET time=1; INSERT INTO inventory_rows (source, key, kind, name, hash) VALUES ('src', 'key', 'wt', 'old', 'h');").unwrap();
            let snapshot = || {
                let stamps: Vec<String> = STAMPS.iter().map(|(query, _)| sql.query_row(query, [], |row| row.get(0)).unwrap()).collect();
                let legacy: i64 = sql.query_row("SELECT COUNT(*) FROM inventory_rows", [], |row| row.get(0)).unwrap();
                (stamps, legacy)
            };
            let before = snapshot();
            let store = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            let error = save(&store, &rows).unwrap_err();
            assert_eq!(ReadOnlyRefusal::of(&error), Some(ReadOnlyRefusal::new(case)), "{case}");
            drop(store);
            assert_eq!(snapshot(), before, "{case}: content changed");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "read-only repeat cases failed: {failed:?}");
}
