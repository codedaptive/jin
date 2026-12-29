// codechi:test zit
use crate::opening::open_store::open_store;
use ccsrv_db::OpenMode;
use std::fs::File;

#[test]
fn only_an_exclusive_lock_counts_as_a_prune() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    assert!(!db.prune_held().unwrap());
    let lock = db.prune_lock().unwrap();
    assert!(db.prune_held().unwrap());
    drop(lock);
    assert!(!db.prune_held().unwrap());
    let probe = File::open(db.0.path.with_extension("prune-lock")).unwrap();
    probe.try_lock_shared().unwrap();
    assert!(!db.prune_held().unwrap());
}
