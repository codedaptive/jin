// codechi:test zit
use ccsrv_db::{
    persistence_kit::{ColumnDeclaration as C, SchemaDeclaration, TableDeclaration, TypedValue},
    Db, OpenMode,
};
use cjin_store::{CallKind, CallStart, FirstCommit, History, Holder, Observations, Receipts, SavedRun, Store};
use cjin_store_db::{open_store, store_path};
use std::path::Path;

fn raw(path: &Path, mode: OpenMode) -> Db {
    let tables = vec![
        TableDeclaration::new("env_digest_pending", vec![C::int("slot")], vec!["slot".into()]),
        TableDeclaration::new("input_blocks", vec![C::int("id"), C::text("data")], vec!["id".into()]),
        TableDeclaration::new("groups", vec![C::text("name"), C::text("hash"), C::text("kind"), C::text("member"), C::text("member_hash")], vec!["name".into(), "hash".into(), "kind".into(), "member".into()]),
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
fn blob_environment_value_is_digested_and_named() {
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
    assert_eq!(value("broken"), Some(&TypedValue::Text("a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89".into())));
    assert_eq!(value("readable"), Some(&TypedValue::Text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())));
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert_eq!(lines.iter().filter(|line| line.starts_with("broken: ") && line.contains("its value is not text")).count(), 1, "{lines:?}");
}

#[test]
fn opening_group_env_blob_value_names_the_variable_once() {
    use TypedValue::{Blob, Int, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        rows.insert("groups", [
            ("name".into(), Text("group-owner".into())),
            ("hash".into(), Text("group-key".into())),
            ("kind".into(), Text("env".into())),
            ("member".into(), Text("GROUP_VARIABLE".into())),
            ("member_hash".into(), Blob(b"abc".to_vec())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "GROUP_VARIABLE");
    let line = unread[0].to_string();
    for forbidden in ["group-owner", "the store's environment values", "abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"] {
        assert!(!line.contains(forbidden), "{line}");
    }
    assert_eq!(store.unread_calls(), unread);
}

#[test]
fn opening_group_env_unreadable_member_is_named_under_its_group_once() {
    use TypedValue::{Blob, Int, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        rows.insert("groups", [
            ("name".into(), Text("group-owner".into())),
            ("hash".into(), Text("group-key".into())),
            ("kind".into(), Text("env".into())),
            ("member".into(), Blob(b"UNREADABLE_MEMBER_BYTES".to_vec())),
            ("member_hash".into(), Text("abc".into())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "group-owner");
    assert_eq!(unread[0].reason, "its name cannot be read");
    let line = unread[0].to_string();
    assert!(!line.contains("UNREADABLE_MEMBER_BYTES"));
    assert!(!line.contains(&format!("{:?}", b"UNREADABLE_MEMBER_BYTES".to_vec())));
    assert_eq!(store.unread_calls(), unread);
}

#[test]
fn opening_a_store_digests_blob_caller_env_bytes_and_names_the_record_once() {
    use TypedValue::{Blob, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), TypedValue::Int(0))].into()).map_err(Db::kit)?;
        rows.insert("receipt_caller_env", [
            ("receipt".into(), Text("receipt".into())),
            ("name".into(), Text("CALLER_VALUE".into())),
            ("value".into(), Blob(vec![0xff, 0, b'a'])),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "CALLER_VALUE");
    let db = raw(&path, OpenMode::Write);
    let rows = db.read(|rows| rows.query("receipt_caller_env", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name"), Some(&Text("CALLER_VALUE".into())));
    assert_eq!(rows[0].get("value"), Some(&Text("f9789675a25a87605b0d60387568e25cda7b568653ecdc42e9248588dc70acd5".into())));
}

macro_rules! live_blob_caller_env_case {
    ($name:ident, $mode:expr, $rewritten:expr) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
            let path = store_path(dir.path(), "proof");
            let sql = raw(&path, OpenMode::Write);
            let pending = sql.read(|rows| rows.query("env_digest_pending", None, &[], None, None).map_err(Db::kit)).unwrap();
            assert!(pending.is_empty(), "{pending:?}");
            sql.write(|rows| {
                for receipt in ["receipt", "another-receipt"] {
                    rows.insert("receipt_caller_env", [
                        ("receipt".into(), TypedValue::Text(receipt.into())),
                        ("name".into(), TypedValue::Text("ENV".into())),
                        ("value".into(), TypedValue::Blob(vec![0xff])),
                    ].into()).map_err(Db::kit)?;
                }
                Ok(())
            }).unwrap();
            drop(sql);

            let store = open_store(dir.path(), "proof", "proof", $mode).unwrap();
            let sql = raw(&path, OpenMode::ReadOnly);
            let value = |receipt: &str| {
                let rows = sql.read(|rows| rows.query("receipt_caller_env", None, &[], None, None).map_err(Db::kit)).unwrap();
                assert_eq!(rows.len(), 2);
                rows.iter().find(|row| row.get("receipt") == Some(&TypedValue::Text(receipt.into())))
                    .and_then(|row| row.get("value")).cloned()
            };
            for receipt in ["receipt", "another-receipt"] {
                assert_eq!(value(receipt), Some(TypedValue::Blob(vec![0xff])));
            }
            assert!(store.unread_calls().is_empty());
            let expected = if $rewritten {
                TypedValue::Text("a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89".into())
            } else {
                TypedValue::Blob(vec![0xff])
            };
            for receipt in ["receipt", "another-receipt"] {
                assert_eq!(store.caller_env_of_receipt(receipt), Ok(None));
                assert_eq!(value(receipt), Some(expected.clone()));
            }
            let unread = store.unread_calls();
            assert_eq!(unread.len(), 2, "{unread:?}");
            for item in &unread {
                assert_eq!(item.name, "ENV");
                assert_eq!(item.reason.matches("its value is not text").count(), 1, "{unread:?}");
            }
            for receipt in ["receipt", "another-receipt"] {
                assert_eq!(store.caller_env_of_receipt(receipt), Ok(None));
                assert_eq!(value(receipt), Some(expected.clone()));
            }
            assert_eq!(store.unread_calls(), unread);
            if !$rewritten {
                let another = open_store(dir.path(), "proof", "proof", OpenMode::ReadOnly).unwrap();
                assert!(another.unread_calls().is_empty());
                for receipt in ["receipt", "another-receipt"] {
                    assert_eq!(another.caller_env_of_receipt(receipt), Ok(None));
                    assert_eq!(value(receipt), Some(TypedValue::Blob(vec![0xff])));
                }
                let unread_again = another.unread_calls();
                assert_eq!(unread_again.len(), 2, "{unread_again:?}");
                for item in &unread_again {
                    assert_eq!(item.name, "ENV");
                    assert!(item.reason.contains("its value is not text"), "{unread_again:?}");
                }
            }
        }
    };
}

live_blob_caller_env_case!(live_blob_caller_env_write, OpenMode::Write, true);
live_blob_caller_env_case!(live_blob_caller_env_read_only, OpenMode::ReadOnly, false);

#[test]
fn absent_caller_environment_values_are_preserved_without_digesting() {
    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let sql = raw(&path, OpenMode::Write);
    let cases = [
        ("absent_text", TypedValue::Text("-".into())),
        ("absent_blob", TypedValue::Blob(b"-".to_vec())),
    ];
    sql.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), TypedValue::Int(0))].into()).map_err(Db::kit)?;
        for (name, value) in &cases {
            rows.insert("receipt_caller_env", [
                ("receipt".into(), TypedValue::Text("receipt".into())),
                ("name".into(), TypedValue::Text((*name).into())),
                ("value".into(), value.clone()),
            ].into()).map_err(Db::kit)?;
        }
        Ok(())
    }).unwrap();
    drop(sql);

    let _store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let sql = raw(&path, OpenMode::ReadOnly);
    let rows = sql.read(|rows| rows.query("receipt_caller_env", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), cases.len());
    for (name, expected) in &cases {
        let value = rows.iter().find(|row| row.get("name") == Some(&TypedValue::Text((*name).into())))
            .and_then(|row| row.get("value"));
        assert_eq!(value, Some(expected), "{name}");
    }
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
    assert_eq!(store.first_commit(), Ok(FirstCommit::Unreadable("its first commit cannot be read".into())));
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
