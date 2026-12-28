// codechi:test zit
use super::super::{open_at::open_at, predicates::{keys, values}, probe_first_commit::probe_first_commit};
use ccsrv_db::{Db, OpenMode, persistence_kit::{Column, StoragePredicate, TypedValue}};
use cjin_store::{OpenError, Store};
use crate::{open_store, store_path};

const C: &str = "cccccccccccc3333333333333333333333333333";
const Z: &str = "bbbbbbbbbbbb2222222222222222222222222222";
const SHORT: &str = "aaaaaaaaaaaa";

#[test]
fn adopt_first_commit() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, C, OpenMode::Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    let db = open_at(&path, OpenMode::Write).unwrap();
    db.write(|store| {
        store.delete("store_identity", &StoragePredicate::Eq(Column::new("store_identity", "slot"), TypedValue::Int(0))).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    assert_eq!(probe_first_commit(&path, SHORT, C), Ok(()), "empty probe");
    let other = open_at(&path, OpenMode::Write).unwrap();
    other.write(|store| {
        store.upsert("store_identity", values(&[("first_commit", Z)], &[("slot", 0)]), &keys(&["slot"])).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    assert_eq!(super::adopt_first_commit(&db, &path, SHORT, C), Err(OpenError::NotThisRepository {
        path: path.clone(), recorded: Z.into(), asked: C.into(),
    }), "stale probe");
    assert_eq!(open_store(dir.path(), SHORT, Z, OpenMode::ReadOnly).unwrap().first_commit(), Ok(Some(Z.into())), "identity retained");
}
