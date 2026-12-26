// codechi:test zit
#[allow(dead_code)]
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, WT};
use cjin_store::{BuildReads, History, Store};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use std::time::{SystemTime, UNIX_EPOCH};
use support::{both, prune};

fn rows() -> Vec<Row> {
    vec![Row::new(WT, "source.rs", "hash")]
}

fn set_time(sql: &Connection, time: Option<&str>) {
    assert_eq!(sql.execute("UPDATE crate_builds SET time=?1 WHERE unit='unit' AND artifact='artifact'", [time]).unwrap(), 1);
}

fn time(sql: &Connection) -> Option<String> {
    sql.query_row("SELECT time FROM crate_builds WHERE unit='unit' AND artifact='artifact'", [], |r| r.get(0)).unwrap()
}

#[test]
fn read_only_missing_build_tables_answer_empty() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    Connection::open(store_path(dir.path(), "proof")).unwrap()
        .execute_batch("DROP TABLE test_programs; DROP TABLE crate_builds;").unwrap();
    let db = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(db.programs("a"), Ok(std::collections::BTreeSet::new()));
    assert_eq!(db.build_reads("unit", "artifact"), Ok(None));
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let present: i64 = sql.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('test_programs', 'crate_builds')",
        [], |r| r.get(0)).unwrap();
    assert_eq!(present, 0);
}

#[test]
fn save_build_reads_stamps_utc_time_near_now() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let stamp = time(&sql).unwrap();
    assert_eq!(stamp.len(), 20);
    assert_eq!(stamp.as_bytes()[10], b'T');
    assert!(stamp.ends_with('Z'));
    let seconds: String = sql.query_row("SELECT strftime('%s', ?1)", [&stamp], |r| r.get(0)).unwrap();
    let seconds: u64 = seconds.parse().unwrap();
    assert!(seconds.saturating_add(60) >= before && seconds <= after.saturating_add(60), "{stamp}");
}

macro_rules! expired_case {
    ($name:ident, $run:expr) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
            db.save_build_reads("unit", "artifact", &rows()).unwrap();
            let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
            set_time(&sql, Some("2000-01-01T00:00:00Z"));
            let run: fn(&dyn Store) = $run;
            run(&db);
            assert_eq!(db.build_reads("unit", "artifact").unwrap(), None);
        }
    };
}

expired_case!(prune_all_removes_expired_build_reads, |s| { s.prune_all(&prune()).unwrap(); });
expired_case!(prune_removes_expired_build_reads, |s| s.prune(&prune()).unwrap());
expired_case!(prune_after_stop_removes_expired_build_reads, |s| s.prune_after_stop(&prune()).unwrap());

#[test]
fn prune_all_keeps_a_six_day_old_build() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let six_days: String = sql.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-6 days')", [], |r| r.get(0)).unwrap();
    set_time(&sql, Some(&six_days));
    db.prune_all(&prune()).unwrap();
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
}

#[test]
fn prune_all_stamps_and_keeps_an_undated_build() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    set_time(&sql, None);
    db.prune_all(&prune()).unwrap();
    assert!(time(&sql).is_some());
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
}

#[test]
fn build_reads_on_write_refreshes_an_expired_build() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    set_time(&sql, Some("2000-01-01T00:00:00Z"));
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
    db.prune_all(&prune()).unwrap();
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
}

#[test]
fn build_reads_on_read_only_leaves_time_unchanged_and_the_build_expires() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    set_time(&sql, Some("2000-01-01T00:00:00Z"));
    let read_only = open_store(dir.path(), "proof", "proof", ReadOnly).unwrap();
    assert_eq!(read_only.build_reads("unit", "artifact").unwrap(), Some(rows()));
    assert_eq!(time(&sql).as_deref(), Some("2000-01-01T00:00:00Z"));
    drop(read_only);
    db.prune_all(&prune()).unwrap();
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), None);
}

#[test]
fn prune_all_keeps_a_newly_saved_build_in_both_stores() {
    both(|db| {
        db.save_build_reads("unit", "artifact", &rows()).unwrap();
        db.prune_all(&prune()).unwrap();
        assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
    });
}

#[test]
fn writing_open_records_the_schema_version() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |r| r.get(0)).unwrap();
    assert_eq!(version, support::VERSION);
}

#[test]
fn writing_open_upgrades_version_eleven_builds_without_losing_them() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    db.save_build_reads("unit", "artifact", &rows()).unwrap();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let has_time: i64 = sql.query_row("SELECT count(*) FROM pragma_table_info('crate_builds') WHERE name='time'", [], |r| r.get(0)).unwrap();
    if has_time == 1 { sql.execute_batch("ALTER TABLE crate_builds DROP COLUMN time").unwrap(); }
    sql.execute_batch("UPDATE _storagekit_migrations SET version=11 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build;").unwrap();
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    assert_eq!(time(&sql), None);
    assert_eq!(db.build_reads("unit", "artifact").unwrap(), Some(rows()));
}

#[test]
fn writing_open_keeps_no_prune_running_table() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let count: i64 = sql.query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='prune_running'", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0);
}

#[test]
fn writing_open_of_unwritten_version_twelve_is_refused_and_leaves_it_at_twelve() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("UPDATE _storagekit_migrations SET version=12 WHERE kit_id='ccjin'", []).unwrap();
    let result = open_store(dir.path(), "proof", "proof", Write);
    assert!(result.is_err(), "writing open accepted schema version 12");
    let error = match result { Err(error) => error.to_string(), Ok(_) => unreachable!() };
    assert!(error.contains("unknown schema 12"), "{error}");
    assert!(!error.contains("migration"), "{error}");
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 12);
}

#[test]
fn build_reads_miss_on_a_write_handle_takes_no_write_lock() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("BEGIN IMMEDIATE").unwrap();
    let result = db.build_reads("unit", "missing");
    sql.execute_batch("ROLLBACK").unwrap();
    assert_eq!(result, Ok(None));
}

#[test]
fn read_only_open_refuses_unwritten_schema_version_twelve() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute("UPDATE _storagekit_migrations SET version=12 WHERE kit_id='ccjin'", []).unwrap();
    drop(sql);
    assert!(open_store(dir.path(), "proof", "proof", ReadOnly).is_err());
}
