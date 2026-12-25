// codechi:test zit
#[allow(dead_code)]
mod support;
use ccsrv_db::OpenMode;
use cjin_store::{History, Unusable};
use cjin_store_db::{open_store, store_path};
use rusqlite::Connection;

#[test]
fn prune_busy_with_an_unlocked_sidecar_is_an_ordinary_fault() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let lock = std::fs::File::create(cjin_store_db::store_path(dir.path(), "proof").with_extension("prune-lock")).unwrap();
    let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
    sql.execute_batch("BEGIN IMMEDIATE").unwrap();
    let error = db.prune_all(&support::prune()).unwrap_err();
    sql.execute_batch("ROLLBACK").unwrap();
    let reason = Unusable::of(&error).unwrap().reason;
    assert!(reason.starts_with("prune_all:"), "{reason}");
    assert_ne!(reason, Unusable::PRUNE_RUNNING);
    lock.try_lock().unwrap();
}
