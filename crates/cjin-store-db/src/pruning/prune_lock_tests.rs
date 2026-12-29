// codechi:test zit
use crate::opening::open_store::open_store;
use ccsrv_db::OpenMode;
use cjin_store::Unusable;

#[test]
fn only_one_handle_can_hold_the_lock_until_drop() {
    let dir = tempfile::tempdir().unwrap();
    let open = || open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let first = open();
    let second = open();
    let lock = first.prune_lock().unwrap();
    let error = second.prune_lock().unwrap_err();
    assert_eq!(Unusable::of(&error).unwrap().reason, Unusable::PRUNE_RUNNING);
    drop(lock);
    assert_eq!(second.marked(), Err(error));
    assert!(open().prune_lock().is_ok());
}
