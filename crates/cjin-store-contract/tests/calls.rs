// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode::Write;
use cjin_store::{History, Observations, Prune, StoredOutcome};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::{both_handles_inspected, prune, run, start};

#[test]
fn writing_open_upgrades_version_sixteen_without_reclassifying_old_results() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let v1 = [("compiler".into(), "1".into())];
    let v2 = [("compiler".into(), "2".into())];
    let old = db.save_runs_made_with(&[run("old", "pass", &[])], "cargo", "crates/a", &v1).unwrap()[0].clone();
    drop(db);
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("UPDATE _storagekit_migrations SET version=16 WHERE kit_id='ccjin'; ALTER TABLE version_sets DROP COLUMN root; ALTER TABLE observations DROP COLUMN build;").unwrap();
    drop(sql);
    let db = open_store(dir.path(), "proof", "proof", Write).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let version: i64 = sql.query_row("SELECT version FROM _storagekit_migrations WHERE kit_id='ccjin'", [], |row| row.get(0)).unwrap();
    assert_eq!(version, support::VERSION);
    let root: i64 = sql.query_row("SELECT count(*) FROM pragma_table_info('version_sets') WHERE name='root'", [], |row| row.get(0)).unwrap();
    assert_eq!(root, 1);
    drop(sql);
    db.save_runs_made_with(&[run("new", "pass", &[])], "cargo", "crates/a", &v2).unwrap();
    db.prune(&Prune { versions: vec![(("cargo".into(), "crates/a".into()), v2.to_vec())], ..prune() }).unwrap();
    assert_eq!(db.observation_of(&old).unwrap().map(|row| row.outcome), Some(StoredOutcome::Result("pass".into())));
}

#[test]
fn only_the_newest_twenty_unclosed_calls_remain() {
    both_handles_inspected(|open, _, _| {
        let tagged = open();
        tagged.start_call(&start(30, 30, "/work")).unwrap();
        assert!(tagged.unclosed_calls().unwrap().is_empty());
        tagged.close_call(None).unwrap();
        let mut handles = Vec::new();
        for pid in 1..=25 {
            let handle = open();
            handle.start_call(&start(pid, i64::from(pid), "/work")).unwrap();
            handle.hold_answered(&["held".into()], &[], &[]).unwrap();
            handles.push(handle);
        }
        let open_calls = handles[0].unclosed_calls().unwrap();
        assert_eq!(open_calls.len(), 20);
        assert_eq!(open_calls.iter().map(|c| c.pid).collect::<Vec<_>>(),
            [25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
        let older = open();
        older.start_call(&start(26, 0, "/work")).unwrap();
        older.hold_answered(&["held".into()], &[], &[]).unwrap();
        assert_eq!(older.unclosed_calls().unwrap(), open_calls);
        older.close_call(None).unwrap();
        assert_eq!(older.unclosed_calls().unwrap(), open_calls);
        for handle in &handles[5..] { handle.close_call(None).unwrap(); }
        let later = open();
        later.start_call(&start(2, 2, "/work")).unwrap();
        later.hold_answered(&["held".into()], &[], &[]).unwrap();
        let remaining = later.unclosed_calls().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!((remaining[0].pid, remaining[0].started_ms), (2, 2));
        handles[0].close_call(None).unwrap();
        assert_eq!(later.unclosed_calls().unwrap(), remaining);
    });
}
