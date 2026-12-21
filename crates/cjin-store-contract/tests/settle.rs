// codechi:test zit
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::{History, Live, Observations, Prune, RegistrationIndex, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use store_memory::Memory;

fn seed(sql: &Connection, test: &str, output: &str) {
    sql.execute("INSERT INTO registrations VALUES (?1,'key',42,'p',123)", [test]).unwrap();
    sql.execute("INSERT INTO observations VALUES (?1,?1,'key','error',0,123,'cjin',0)", [test]).unwrap();
    sql.execute("INSERT INTO outputs VALUES (?1,?2)", rusqlite::params![test, output]).unwrap();
}

#[test]
fn writing_open_settles_old_error_outputs() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    let head = "h".repeat(32768);
    let tail = "t".repeat(32768);
    let cases = [
        ("long_skip", format!("{head}\nthe test was skipped when run\n{tail}"), "skipped"),
        ("long_error", format!("{head}\nreal error\n{tail}"), "error"),
        ("short_skip", "the test was skipped when run".into(), "skipped"),
    ];
    for (test, output, _) in &cases { seed(&sql, test, output); }
    sql.execute("DELETE FROM call_ids WHERE slot=2", []).unwrap();
    let store = open_store(dir.path(), "proof", Write).unwrap();
    for (test, output, outcome) in &cases {
        let observations = store.observations_of(&[(*test).into()]).unwrap();
        assert_eq!(observations[&((*test).into(), "key".into())][0].outcome, *outcome, "{test}");
        assert_eq!(store.output_for(test).unwrap().as_deref(), Some(output.as_str()), "{test}");
    }
}

#[test]
fn reads_refuse_unsettled_store_until_a_writing_open_finishes() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", Write).unwrap());
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    seed(&sql, "legacy", "the test was skipped when run");
    sql.execute("DELETE FROM call_ids WHERE slot=2", []).unwrap();
    let reader = open_store(dir.path(), "proof", ReadOnly).unwrap();
    let error = reader.observations_of(&["legacy".into()]).err().unwrap();
    assert_eq!(Unusable::of(&error).unwrap().reason,
        "the store is settling older results; the next writing call continues it, or ccjin prune settles it now");
    assert!(!reader.read_budget_passed());
    assert!(reader.prune_after_stop(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).is_err());
    drop(reader);
    let store = open_store(dir.path(), "proof", Write).unwrap();
    let observations = store.observations_of(&["legacy".into()]).unwrap();
    assert_eq!(observations[&("legacy".into(), "key".into())][0].outcome, "skipped");
    assert!(!store.read_budget_passed());
}

#[test]
fn memory_is_ready_from_the_start() {
    let store = Memory::default();
    assert!(store.rows_of("a", "key").unwrap().is_empty());
    assert!(!store.read_budget_passed());
}
