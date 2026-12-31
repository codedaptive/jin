// codechi:test zit
use crate::opening::open_store::open_store;
use ccsrv_db::{DbError, OpenMode};
use cjin_store::ReadOnlyRefusal;

#[test]
fn guard_decides_whether_the_block_runs() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "guard", "guard", OpenMode::Write).unwrap();
    let denied = db.write_guarded::<()>("save", |_| Err("blocked".into()), |_| panic!("write ran"));
    assert!(matches!(denied, Err(DbError::Backend(reason)) if reason == "blocked"));
    assert_eq!(db.write_guarded("save", |_| Ok(()), |_| Ok(42)).unwrap(), 42);
}

#[test]
fn guard_refusal_leaves_the_latch_empty_at_zero_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let db = open_store(dir.path(), "guard", "guard", OpenMode::Write).unwrap()
        .with_deadline(cjin_store::Deadline::new(std::time::Duration::ZERO));
    let denied = db.write_guarded("save", |_| Err("blocked".into()), |_| Ok(()));
    assert!(matches!(denied, Err(DbError::Backend(reason)) if reason == "blocked"));
    assert_eq!(db.marked(), Ok(()));
}

#[test]
fn read_only_refuses_before_the_guard() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "guard", "guard", OpenMode::Write).unwrap());
    let db = open_store(dir.path(), "guard", "guard", OpenMode::ReadOnly).unwrap();
    let error = db.write_guarded::<()>("save", |_| panic!("guard ran"), |_| panic!("write ran")).unwrap_err();
    assert_eq!(ReadOnlyRefusal::of(&error.to_string()).unwrap().call, "save");
}
