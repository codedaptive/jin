// codechi:test zit
use ccsrv_db::{
    persistence_kit::{ColumnDeclaration as C, SchemaDeclaration, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{CallKind, CallStart, History, Holder, Observations, SavedRun, Store};
use cjin_store_db::{open_store, store_path};
use std::path::Path;

fn raw(path: &Path, mode: OpenMode) -> Db {
    let tables = vec![
        TableDeclaration::new("env_digest_pending", vec![C::int("slot")], vec!["slot".into()]),
        TableDeclaration::new("input_blocks", vec![C::int("id"), C::text("data")], vec!["id".into()]),
        TableDeclaration::new("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], vec!["receipt".into(), "name".into()]),
        TableDeclaration::new("store_identity", vec![C::int("slot"), C::text("first_commit")], vec!["slot".into()]),
        TableDeclaration::new("holds", vec![C::text("holder"), C::text("name"), C::text("what"), C::text("id"), C::int("serial")], vec!["holder".into(), "name".into(), "what".into(), "id".into()]),
    ];
    Db::open(path, &SchemaDeclaration::new("ccjin", 21, tables), mode).unwrap()
}

#[test]
fn undecodable_input_block_is_preserved_and_named() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = raw(&path, OpenMode::Write);
    sql.write(|store| {
        store.insert("env_digest_pending", [("slot".into(), TypedValue::Int(0))].into()).map_err(Db::kit)?;
        store.insert("input_blocks", [
            ("id".into(), TypedValue::Int(77)),
            ("data".into(), TypedValue::Text("not rows".into())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(sql);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = raw(&path, OpenMode::ReadOnly);
    let blocks = sql.read(|rows| rows.query("input_blocks", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].get("id"), Some(&TypedValue::Int(77)));
    assert_eq!(blocks[0].get("data"), Some(&TypedValue::Text("not rows".into())));
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert!(lines.iter().any(|line| line == "the store's input blocks: a stored record cannot be read (its rows cannot be decoded); it is left as it is."), "{lines:?}");
}

fn run() -> SavedRun<'static> {
    SavedRun {
        test: "test", key: "key", rows: &[], duration_ms: 1, platform: "platform", outcome: "pass",
        reason: None, output: "", caller: "caller", group: None,
    }
}

#[test]
fn unreadable_environment_value_is_preserved_and_named() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = raw(&path, OpenMode::Write);
    sql.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), TypedValue::Int(0))].into()).map_err(Db::kit)?;
        for (name, value) in [("broken", TypedValue::Blob(vec![0xff])), ("readable", TypedValue::Text("abc".into()))] {
            rows.insert("receipt_caller_env", [
                ("receipt".into(), TypedValue::Text("receipt".into())),
                ("name".into(), TypedValue::Text(name.into())),
                ("value".into(), value),
            ].into()).map_err(Db::kit)?;
        }
        Ok(())
    }).unwrap();
    drop(sql);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = raw(&path, OpenMode::ReadOnly);
    let rows = sql.read(|rows| rows.query("receipt_caller_env", None, &[], None, None).map_err(Db::kit)).unwrap();
    let value = |name: &str| rows.iter().find(|row| row.get("name") == Some(&TypedValue::Text(name.into())))
        .and_then(|row| row.get("value"));
    assert_eq!(value("broken"), Some(&TypedValue::Blob(vec![0xff])));
    assert_eq!(value("readable"), Some(&TypedValue::Text(cjin_rows::env_digest(Some(b"abc")))));
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert!(lines.iter().any(|line| line == "the store's environment values: a stored record cannot be read (its value cannot be read); it is left as it is."), "{lines:?}");
}

#[test]
fn unreadable_first_commit_is_preserved_and_named_once() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = raw(&path, OpenMode::Write);
    sql.write(|rows| rows.upsert("store_identity", [
        ("slot".into(), TypedValue::Int(0)),
        ("first_commit".into(), TypedValue::Blob(vec![0xff])),
    ].into(), &["slot".into()]).map_err(Db::kit)).unwrap();
    drop(sql);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = raw(&path, OpenMode::ReadOnly);
    let rows = sql.read(|rows| rows.query("store_identity", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("first_commit"), Some(&TypedValue::Blob(vec![0xff])));
    assert_eq!(store.first_commit(), Ok(None));
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert_eq!(lines.iter().filter(|line| *line == "the store's first commit: a stored record cannot be read (its first commit cannot be read); it is left as it is.").count(), 1, "{lines:?}");
}

#[test]
fn unreadable_settled_hold_is_named_on_close() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = raw(&path, OpenMode::Write);
    let folder = dir.path().join("work");
    sql.write(|rows| rows.insert("holds", [
        ("holder".into(), TypedValue::Text("folder".into())),
        ("name".into(), TypedValue::Text(folder.to_string_lossy().into_owned())),
        ("what".into(), TypedValue::Text("settled".into())),
        ("id".into(), TypedValue::Blob(vec![0xff])),
        ("serial".into(), TypedValue::Int(1)),
    ].into()).map_err(Db::kit)).unwrap();
    drop(sql);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.start_call(&CallStart { pid: 1, started_ms: 1, folder: folder.clone(), commit: None, kind: CallKind::Prove }).unwrap();
    store.save_run(&run()).unwrap();
    store.close_call(Some(&Holder { folder, commit: None, results: vec![], receipts: vec![], listings: vec![] })).unwrap();
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert!(lines.iter().any(|line| line == "a hold Jin cannot read (its order cannot be read); it holds nothing"), "{lines:?}");
}
