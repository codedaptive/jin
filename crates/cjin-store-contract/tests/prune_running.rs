// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode;
use cjin_store::{History, Observations, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;
use support::run;

#[test]
fn a_running_prune_latches_a_write_that_times_out() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    db.start_call(1, 1).unwrap();
    let id = db.save_run(&run("seed", "pass", &[])).unwrap();
    let lock = std::fs::File::create(cjin_store_db::store_path(dir.path(), "proof").with_extension("prune-lock")).unwrap();
    lock.try_lock().unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("BEGIN IMMEDIATE").unwrap();
    let seen = db.observations_of(&["a".into()]).unwrap();
    let seed = &seen[&("a".into(), "seed".into())][0];
    assert_eq!(seed.id, id);
    assert_eq!(seed.outcome, "pass");
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
    let first = db.start_call(2, 2).unwrap_err();
    sql.execute_batch("ROLLBACK").unwrap();
    assert_eq!(Unusable::of(&first).unwrap().reason, Unusable::PRUNE_RUNNING);
    let second = db.start_call(3, 3).unwrap_err();
    assert_eq!(Unusable::of(&second).unwrap().reason, Unusable::PRUNE_RUNNING);
    let saved = db.save_run(&run("k", "pass", &[])).unwrap_err();
    assert_eq!(Unusable::of(&saved).unwrap().reason, Unusable::PRUNE_RUNNING);
    let fresh = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
    assert!(!fresh.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k".into())));
    drop(lock);
    assert!(open_store(dir.path(), "proof", OpenMode::Write).unwrap().start_call(4, 4).is_ok());
}
