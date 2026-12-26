// codechi:test zit
#[allow(dead_code)]
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::{BuildReads, History, ReadOnlyRefusal, RegistrationIndex};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::prune;

#[test]
fn build_writes_survive_pruning_without_a_saved_run() {
    fn check(db: &(impl BuildReads + History)) {
        db.save_build_writes("unit", &["b".into(), "a".into()]).unwrap();
        db.prune_all(&prune()).unwrap();
        assert_eq!(db.build_writes("unit"), Ok(vec!["b".into(), "a".into()]));
    }

    check(&store_memory::Memory::default());
    let dir = tempfile::tempdir().unwrap();
    check(&open_store(dir.path(), "proof", "proof", Write).unwrap());
}

#[test]
fn build_reads_suite_on_both_stores() {
    cjin_store_contract::build_reads_suite(store_memory::Memory::default);
    let dirs = std::cell::RefCell::new(Vec::new());
    cjin_store_contract::build_reads_suite(|| {
        let dir = tempfile::tempdir().unwrap();
        let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
        dirs.borrow_mut().push(dir);
        db
    });
}

#[test]
fn read_only_build_writes_are_readable_but_cannot_be_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_writes("unit", &["b".into(), "a".into()]).unwrap();
    let rows = vec![cjin_rows::Row::new("file", "a", "hash-a"), cjin_rows::Row::new("file", "b", "hash-b")];
    db.save_build_reads("unit", "artifact", &rows).unwrap();
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(db.build_reads("unit", "artifact"), Ok(Some(rows)));
    cjin_store_contract::build_reads_read_only_suite(&db, "unit", &["b".into(), "a".into()]);
    drop(db);
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(db.build_writes("unit"), Ok(vec!["b".into(), "a".into()]));
}

macro_rules! latched_build_writes {
    ($name:ident, $mode:expr) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_build_writes("unit", &["original".into()]).unwrap();
            drop(db);
            let db = open_store(dir.path(), "proof", "proof", $mode).unwrap()
                .with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
            let held = db.rows_of("a", "k").unwrap_err();
            assert!(cjin_store::Unusable::of(&held).is_some());
            assert!(ReadOnlyRefusal::of(&held).is_none());
            assert_eq!(db.build_writes("unit").unwrap_err(), held);
            assert_eq!(db.save_build_writes("unit", &["replacement".into()]).unwrap_err(), held);
            drop(db);
            let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
            assert_eq!(db.build_writes("unit"), Ok(vec!["original".into()]));
        }
    };
}

latched_build_writes!(read_only_latched_build_writes_answer_the_held_fault, ReadOnly);
latched_build_writes!(write_mode_latched_build_writes_answer_the_held_fault, Write);

#[test]
fn version_thirteen_read_only_is_empty_and_write_open_upgrades() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("DROP TABLE build_writes;
        ALTER TABLE calls DROP COLUMN folder;
        ALTER TABLE calls DROP COLUMN head;
        ALTER TABLE calls DROP COLUMN kind;
        ALTER TABLE calls DROP COLUMN last_write;
        UPDATE _storagekit_migrations SET version=13 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build;").unwrap();
    drop(sql);

    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(db.build_writes("unit"), Ok(vec![]));
    drop(db);

    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 19);
    let columns: i64 = sql.query_row(
        "SELECT count(*) FROM pragma_table_info('calls') WHERE name IN ('folder', 'head', 'kind', 'last_write')",
        [], |r| r.get(0),
    ).unwrap();
    assert_eq!(columns, 4);
    assert_eq!(db.build_writes("unit"), Ok(vec![]));
    db.save_build_writes("unit", &["built".into()]).unwrap();
    assert_eq!(db.build_writes("unit"), Ok(vec!["built".into()]));
}
