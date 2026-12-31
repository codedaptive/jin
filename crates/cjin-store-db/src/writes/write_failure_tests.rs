// codechi:test zit
use crate::opening::open_store::open_store;
use ccsrv_db::{DbError, OpenMode};
use cjin_store::Unusable;

#[test]
fn only_busy_during_a_prune_latches_prune_running() {
    let dir = tempfile::tempdir().unwrap();
    let open = || open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let busy = || DbError::Busy("database is locked".into());
    let owner = open();
    let lock = owner.prune_lock().unwrap();
    let writer = open();
    let error = writer.write_failure("save", busy());
    assert_eq!(Unusable::of(&error).unwrap().reason, Unusable::PRUNE_RUNNING);
    assert_eq!(writer.marked(), Err(error));
    let other = open().write_failure("save", DbError::Backend("bad row".into()));
    let reason = Unusable::of(&other).unwrap().reason;
    assert!(reason.starts_with("save:") && reason.contains("bad row"));
    drop(lock);
    let free = open().write_failure("save", busy());
    assert!(Unusable::of(&free).unwrap().reason.starts_with("save:"));
}

#[test]
fn a_failed_probe_names_the_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    db.0.path.push("invalid\0name");
    let error = db.write_failure("save", DbError::Busy("database is locked".into()));
    assert!(Unusable::of(&error).unwrap().reason.contains("prune-lock"));
}
