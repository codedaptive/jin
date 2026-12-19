// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::{History, OpenCall};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::both;

#[test]
fn only_the_newest_twenty_unclosed_calls_remain() {
    both(|store| {
        let first = store.start_call(101, 1001).unwrap();
        let second = store.start_call(102, 1002).unwrap();
        let third = store.start_call(103, 1003).unwrap();
        assert!(first < second && second < third);
        store.close_call(second).unwrap();
        store.close_call(second).unwrap();
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.iter().map(|c| (c.pid, c.started_ms)).collect::<Vec<_>>(), [(103, 1003), (101, 1001)]);
        assert!(open[0].id > open[1].id);
        for pid in 1..=25 {
            store.start_call(pid, i64::from(pid)).unwrap();
        }
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.len(), 20);
        assert_eq!(open.iter().map(|c| c.pid).collect::<Vec<_>>(),
            [25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
    });
}

#[test]
fn closing_a_pruned_call_cannot_delete_a_later_call() {
    both(|store| {
        let a = store.start_call(1, 1).unwrap();
        let newer: Vec<_> = (3..=22).map(|pid| store.start_call(pid, i64::from(pid)).unwrap()).collect();
        assert!(store.unclosed_calls().unwrap().iter().all(|call| call.id != a));
        for id in newer {
            store.close_call(id).unwrap();
        }
        let b = store.start_call(2, 2).unwrap();
        assert_ne!(b, a);
        assert!(b > a);
        store.close_call(a).unwrap();
        assert_eq!(store.unclosed_calls().unwrap(), [OpenCall { id: b, pid: 2, started_ms: 2 }]);
    });
}

#[test]
fn version_seven_gains_call_records_only_on_a_writing_open() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=7 WHERE kit_id='ccjin'; DROP TABLE calls; DROP TABLE call_ids;").unwrap();
    let version = || sql.query_row::<i64, _, _>("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'",
        [], |row| row.get(0)).unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    assert!(reader.unclosed_calls().unwrap().is_empty());
    assert_eq!(version(), 7);
    drop(reader);
    let db = open_store(dir.path(), "proof", Write).unwrap();
    assert_eq!(version(), 8);
    assert_eq!(db.start_call(101, 1001).unwrap(), 1);
    assert_eq!(db.unclosed_calls().unwrap(), [OpenCall { id: 1, pid: 101, started_ms: 1001 }]);
}
