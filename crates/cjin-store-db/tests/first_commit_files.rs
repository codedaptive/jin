// codechi:test zit
use ccsrv_db::{Db, OpenMode, persistence_kit::{Column, ColumnDeclaration as C, SchemaDeclaration, StoragePredicate, TableDeclaration, TypedValue}};
use cjin_store::{FirstCommit, OpenError, SetAside, Store};
use cjin_store_db::{open_store as db_open, store_path};
use std::{collections::BTreeMap, path::Path};

const A: &str = "aaaaaaaaaaaa1111111111111111111111111111";
const B: &str = "bbbbbbbbbbbb2222222222222222222222222222";
const C_ID: &str = "cccccccccccc3333333333333333333333333333";
const SHORT: &str = "aaaaaaaaaaaa";

type Values = BTreeMap<String, TypedValue>;

fn raw(path: &Path, version: i32, mode: OpenMode) -> Db {
    let table = |name, cols, keys: &[&str]| TableDeclaration::new(name, cols, keys.iter().map(|s| s.to_string()).collect());
    let tables = vec![
        table("store_identity", vec![C::int("slot"), C::text("first_commit")], &["slot"]),
        table("env_digest_pending", vec![C::int("slot")], &["slot"]),
        table("calls", vec![C::int("id"), C::int("pid"), C::int("started_ms"), C::text("folder").nullable(), C::text("head").nullable(), C::text("kind").nullable(), C::text("last_write").nullable()], &["id"]),
        table("build_writes", vec![C::text("unit"), C::text("files")], &["unit"]),
        table("holds", vec![C::text("holder"), C::text("name"), C::text("what"), C::text("id"), C::int("serial")], &["holder", "name", "what", "id"]),
    ];
    Db::open(path, &SchemaDeclaration::new("ccjin", version, tables), mode, &cjin_store_db::db_options().unwrap()).unwrap()
}

fn identity(path: &Path, value: Option<&str>) {
    let db = raw(path, 22, OpenMode::Write);
    db.write(|store| {
        store.delete("store_identity", &StoragePredicate::Eq(Column::new("store_identity", "slot"), TypedValue::Int(0))).map_err(Db::kit)?;
        if let Some(id) = value {
            let row = [("slot".into(), TypedValue::Int(0)), ("first_commit".into(), TypedValue::Text(id.into()))].into();
            store.upsert("store_identity", row, &["slot".into()]).map_err(Db::kit)?;
        }
        Ok(())
    }).unwrap();
}

#[test]
fn adopt_first_commit() {
    for (label, mode, expected) in [("write", OpenMode::Write, FirstCommit::Id(C_ID.into())), ("read-only", OpenMode::ReadOnly, FirstCommit::None)] {
        let dir = tempfile::tempdir().unwrap();
        drop(db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap());
        let path = store_path(dir.path(), SHORT);
        identity(&path, None);
        let db = db_open(dir.path(), SHORT, C_ID, mode).unwrap();
        assert_eq!(db.first_commit(), Ok(expected), "{label}");
    }
    let dir = tempfile::tempdir().unwrap();
    drop(db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    assert_eq!(db_open(dir.path(), SHORT, B, OpenMode::Write).err(), Some(OpenError::NotThisRepository {
        path, recorded: A.into(), asked: B.into(),
    }), "refused");
    assert_eq!(db_open(dir.path(), SHORT, A, OpenMode::ReadOnly).unwrap().first_commit(), Ok(FirstCommit::Id(A.into())), "retained");
}

#[test]
fn probe_first_commit() {
    let dir = tempfile::tempdir().unwrap();
    drop(db_open(dir.path(), A, A, OpenMode::Write).unwrap());
    identity(&store_path(dir.path(), A), Some(B));
    assert_eq!(db_open(dir.path(), A, A, OpenMode::Write).unwrap().first_commit(), Ok(FirstCommit::Id(B.into())), "full name skips check");
    drop(db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    assert_eq!(db_open(dir.path(), SHORT, B, OpenMode::Write).err(), Some(OpenError::NotThisRepository {
        path, recorded: A.into(), asked: B.into(),
    }), "short name refused");
    assert_eq!(db_open(dir.path(), SHORT, A, OpenMode::ReadOnly).unwrap().first_commit(), Ok(FirstCommit::Id(A.into())), "short name retained");
}

#[test]
fn recorded_first_commit() {
    let dir = tempfile::tempdir().unwrap();
    drop(db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap());
    let path = store_path(dir.path(), SHORT);
    for (label, value, expected) in [("absent", None, FirstCommit::None), ("present", Some(B), FirstCommit::Id(B.into()))] {
        identity(&path, value);
        assert_eq!(db_open(dir.path(), SHORT, B, OpenMode::ReadOnly).unwrap().first_commit(), Ok(expected), "{label}");
    }
}

#[test]
fn open_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = store_path(dir.path(), SHORT);
    assert_eq!(db_open(dir.path(), SHORT, A, OpenMode::ReadOnly).err(), Some(OpenError::Missing(path.clone())), "missing");
    let db = db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap();
    assert!(path.exists(), "write creates store");
    assert_eq!(db.first_commit(), Ok(FirstCommit::Id(A.into())), "created identity");
}

#[test]
fn set_aside() {
    let dir = tempfile::tempdir().unwrap();
    let fresh = db_open(dir.path(), "fresh", A, OpenMode::Write).unwrap();
    assert_eq!(fresh.set_aside(), None, "fresh");
    let old = store_path(dir.path(), A);
    drop(raw(&old, 20, OpenMode::Write));
    let db = db_open(dir.path(), A, A, OpenMode::Write).unwrap();
    assert_eq!(db.set_aside(), Some(SetAside { old, new: dir.path().join(format!("{A}.2.db")) }), "older schema");
    assert_eq!(db.first_commit(), Ok(FirstCommit::Id(A.into())), "identity in current store");
}

#[test]
fn later_steps() {
    let dir = tempfile::tempdir().unwrap();
    drop(db_open(dir.path(), SHORT, A, OpenMode::Write).unwrap());
    let db = raw(&store_path(dir.path(), SHORT), 22, OpenMode::Write);
    let text = |s: &str| TypedValue::Text(s.into());
    let cases: [(&str, Values); 3] = [
        ("calls", [("id".into(), TypedValue::Int(5)), ("pid".into(), TypedValue::Int(2)), ("started_ms".into(), TypedValue::Int(3)), ("folder".into(), text("/work")), ("head".into(), text("abc")), ("kind".into(), text("prove")), ("last_write".into(), text("now"))].into()),
        ("build_writes", [("unit".into(), text("unit")), ("files".into(), text("out"))].into()),
        ("holds", [("holder".into(), text("h")), ("name".into(), text("n")), ("what".into(), text("result")), ("id".into(), text("r")), ("serial".into(), TypedValue::Int(7))].into()),
    ];
    for (table, values) in cases {
        db.write(|store| { store.insert(table, values.clone()).map_err(Db::kit)?; Ok(()) }).unwrap();
        let rows = db.read(|store| store.query(table, None, &[], None, None).map_err(Db::kit)).unwrap();
        assert_eq!(rows.len(), 1, "{table}: row count");
        for (column, value) in values { assert_eq!(rows[0].get(&column), Some(&value), "{table}.{column}"); }
    }
    let rows = db.read(|store| store.query("store_identity", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1, "identity count");
    assert_eq!(rows[0].get("first_commit"), Some(&text(A)), "identity value");
}
