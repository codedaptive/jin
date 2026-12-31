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
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.start_call(&support::start(1, 1, "/work")).unwrap();
    let id = db.save_run(&run("seed", "pass", &[]), &[]).unwrap();
    let lock = std::fs::File::create(cjin_store_db::store_path(dir.path(), "proof").with_extension("prune-lock")).unwrap();
    lock.try_lock().unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("BEGIN IMMEDIATE").unwrap();
    let seen = db.observations_of(&["a".into()]).unwrap();
    let seed = &support::read(&seen[&("a".into(), "seed".into())])[0];
    assert_eq!(seed.id, id);
    assert_eq!(seed.outcome, "pass");
    assert_eq!(db.output_for(&id).unwrap().as_deref(), Some("log"));
    let first = db.hold_answered(&[], &[], &[]).unwrap_err();
    sql.execute_batch("ROLLBACK").unwrap();
    assert_eq!(Unusable::of(&first).unwrap().reason, Unusable::PRUNE_RUNNING);
    let second = db.hold_answered(&[], &[], &[]).unwrap_err();
    assert_eq!(Unusable::of(&second).unwrap().reason, Unusable::PRUNE_RUNNING);
    let saved = db.save_run(&run("k", "pass", &[]), &[]).unwrap_err();
    assert_eq!(Unusable::of(&saved).unwrap().reason, Unusable::PRUNE_RUNNING);
    let fresh = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(!fresh.observations_of(&["a".into()]).unwrap().contains_key(&("a".into(), "k".into())));
    drop(lock);
    let fresh = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    fresh.start_call(&support::start(4, 4, "/work")).unwrap();
    assert!(fresh.hold_answered(&[], &[], &[]).is_ok());
}
