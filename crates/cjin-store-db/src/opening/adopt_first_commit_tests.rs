// codechi:test zit
use super::super::{open_at::open_at, probe_first_commit::probe_first_commit};
use crate::support::predicates::{keys, values};
use ccsrv_db::{Db, OpenMode, persistence_kit::{Column, StoragePredicate, TypedValue}};
use cjin_store::{FirstCommit, OpenError, Store};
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
    assert_eq!(super::adopt_first_commit(&db, &path, SHORT, C).map(|names| names.len()), Err(OpenError::NotThisRepository {
        path: path.clone(), recorded: Z.into(), asked: C.into(),
    }), "stale probe");
    assert_eq!(open_store(dir.path(), SHORT, Z, OpenMode::ReadOnly).unwrap().first_commit(), Ok(FirstCommit::Id(Z.into())), "identity retained");
}

#[test]
fn an_unreadable_first_commit_is_never_recorded_over() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), SHORT, C, OpenMode::Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    let db = open_at(&path, OpenMode::Write).unwrap();
    let blob = TypedValue::Blob(vec![0xff]);
    db.write(|store| {
        let row = [("slot".into(), TypedValue::Int(0)), ("first_commit".into(), blob.clone())].into();
        store.upsert("store_identity", row, &keys(&["slot"])).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    let another = OpenError::NotThisRepository {
        path: path.clone(), recorded: "Jin cannot identify (its first commit cannot be read)".into(), asked: C.into(),
    };
    for (name, expected) in [
        (C, Ok(vec!["the store's first commit: a stored record cannot be read (its first commit cannot be read); it is left as it is.".to_string()])),
        (SHORT, Err(another.clone())),
    ] {
        let named = super::adopt_first_commit(&db, &path, name, C)
            .map(|names| names.iter().map(|unmet| unmet.unread.to_string()).collect::<Vec<_>>());
        assert_eq!(named, expected, "{name}");
        assert_eq!(db.read(super::super::recorded_first_commit::recorded_first_commit).unwrap(),
            FirstCommit::Unreadable("its first commit cannot be read".into()), "{name}: typed identity");
        let rows = db.read(|store| store.query("store_identity", None, &[], None, None).map_err(Db::kit)).unwrap();
        assert_eq!(rows.iter().map(|row| row.get("first_commit")).collect::<Vec<_>>(), [Some(&blob)], "{name}");
    }
    assert_eq!(probe_first_commit(&path, SHORT, C), Err(another), "probe");
}
