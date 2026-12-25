// codechi:test zit
mod support;

use ccsrv_db::OpenMode::Write;
use cjin_rows::{Row, WT};
use cjin_store::{BuildReads, History, Inventories, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::start;

#[test]
fn a_stamp_only_save_opens_no_call_record() {
    let mut failed = Vec::new();
    type Save = fn(&dyn Store, &[Row]);
    let cases: [(&str, Save, usize); 4] = [
        ("same pending", |store, rows| store.save_pending("a", "waiting", rows).unwrap(), 0),
        ("same feedback", |store, _| store.save_feedback("slow", &["t".into()], "msg").unwrap(), 0),
        ("same build reads", |store, rows| store.save_build_reads("unit", "artifact", rows).unwrap(), 0),
        ("same inventory", |store, rows| store.save_inventory_needing("src", "key", rows, &["t".into()], &[], None).unwrap(), 1),
    ];
    for (case, save, expected) in cases {
        for backend in ["memory", "database"] {
            let result = std::panic::catch_unwind(|| {
                let dir = tempfile::tempdir().unwrap();
                let memory = store_memory::Memory::default();
                let database = open_store(dir.path(), "proof", "proof", Write).unwrap();
                let store: &dyn Store = if backend == "memory" { &memory } else { &database };
                let rows = [Row::new(WT, "file", "hash")];
                save(store, &rows);
                if backend == "database" {
                    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
                    sql.execute_batch("UPDATE findings SET time=1; UPDATE crate_builds SET time='2000-01-01T00:00:00Z'; UPDATE inventory SET time=1;").unwrap();
                }
                assert!(store.unclosed_calls().unwrap().is_empty(), "{case} {backend}: before start");
                store.start_call(&start(7, 70, "/work/first")).unwrap();
                save(store, &rows);
                assert_eq!(store.unclosed_calls().unwrap().len(), expected, "{case} {backend}");
            });
            if result.is_err() { failed.push(format!("{case}: {backend}")); }
        }
    }
    assert_eq!(failed, Vec::<String>::new(), "stamp-only call recording cases failed");
}

#[test]
fn a_stamp_only_save_keeps_the_stored_stamp() {
    let mut failed = Vec::new();
    for (case, query, old, changed) in [
        ("pending", "SELECT CAST(time AS TEXT) FROM findings WHERE kind='pending' AND test='a'", "1", false),
        ("feedback", "SELECT CAST(time AS TEXT) FROM findings WHERE kind='slow'", "1", false),
        ("build reads", "SELECT time FROM crate_builds WHERE unit='unit' AND artifact='artifact'", "2000-01-01T00:00:00Z", false),
        ("inventory", "SELECT CAST(time AS TEXT) FROM inventory WHERE source='src' AND key='key'", "1", false),
        ("changed pending", "SELECT CAST(time AS TEXT) FROM findings WHERE kind='pending' AND test='a'", "1", true),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            let rows = [Row::new(WT, "file", "hash")];
            store.save_pending("a", "waiting", &rows).unwrap();
            store.save_feedback("slow", &["t".into()], "msg").unwrap();
            store.save_build_reads("unit", "artifact", &rows).unwrap();
            store.save_inventory_needing("src", "key", &rows, &["t".into()], &[], None).unwrap();
            drop(store);
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            assert_eq!(sql.execute("UPDATE findings SET time=1", []).unwrap(), 2);
            assert_eq!(sql.execute("UPDATE inventory SET time=1", []).unwrap(), 1);
            assert_eq!(sql.execute("UPDATE crate_builds SET time='2000-01-01T00:00:00Z'", []).unwrap(), 1);
            assert_eq!(sql.execute("INSERT INTO inventory_rows (source, key, kind, name, hash) VALUES ('src', 'key', 'wt', 'old', 'h')", []).unwrap(), 1);
            let store = open_store(dir.path(), "proof", "proof", Write).unwrap();
            match case {
                "pending" => store.save_pending("a", "waiting", &rows).unwrap(),
                "feedback" => store.save_feedback("slow", &["t".into()], "msg").unwrap(),
                "build reads" => store.save_build_reads("unit", "artifact", &rows).unwrap(),
                "inventory" => store.save_inventory_needing("src", "key", &rows, &["t".into()], &[], None).unwrap(),
                "changed pending" => store.save_pending("a", "changed", &rows).unwrap(),
                _ => unreachable!(),
            }
            let stamp: String = sql.query_row(query, [], |row| row.get(0)).unwrap();
            let legacy: i64 = sql.query_row("SELECT COUNT(*) FROM inventory_rows WHERE source='src' AND key='key'", [], |row| row.get(0)).unwrap();
            assert_eq!(legacy, if case == "inventory" { 0 } else { 1 }, "{case}: legacy inventory rows");
            if changed {
                assert_ne!(stamp, old, "{case}");
                let message: String = sql.query_row("SELECT message FROM findings WHERE kind='pending' AND test='a'", [], |row| row.get(0)).unwrap();
                assert_eq!(message, "changed", "{case}");
            } else {
                assert_eq!(stamp, old, "{case}");
            }
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "stamp cases failed: {failed:?}");
}
