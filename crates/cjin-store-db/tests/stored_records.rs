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
        TableDeclaration::new("crate_builds", vec![C::text("unit"), C::text("artifact"), C::text("reads"), C::text("time").nullable()], vec!["unit".into(), "artifact".into()]),
        TableDeclaration::new("input_rows", vec![C::int("position"), C::text("kind"), C::text("name"), C::text("hash")], vec!["position".into()]),
        TableDeclaration::new("inventory_rows", vec![C::text("source"), C::text("key"), C::text("kind"), C::text("name"), C::text("hash")], vec!["source".into(), "key".into(), "kind".into(), "name".into()]),
        TableDeclaration::new("registration_rows", vec![C::text("test"), C::text("key"), C::text("kind"), C::text("name"), C::text("hash")], vec!["test".into(), "key".into(), "kind".into(), "name".into()]),
        TableDeclaration::new("input_members", vec![C::text("digest"), C::int("position")], vec!["digest".into(), "position".into()]),
        TableDeclaration::new("input_links", vec![C::text("scope"), C::text("owner"), C::text("key"), C::text("digest")], vec!["scope".into(), "owner".into(), "key".into()]),
        TableDeclaration::new("paths", vec![C::text("kind"), C::text("name"), C::text("hash"), C::text("test"), C::text("key")], vec!["kind".into(), "name".into(), "hash".into(), "test".into(), "key".into()]),
        TableDeclaration::new("row_hashes", vec![C::text("kind"), C::text("name"), C::text("hash")], vec!["kind".into(), "name".into(), "hash".into()]),
        TableDeclaration::new("groups", vec![C::text("name"), C::text("hash"), C::text("kind"), C::text("member"), C::text("member_hash")], vec!["name".into(), "hash".into(), "kind".into(), "member".into()]),
        TableDeclaration::new("receipt_caller_env", vec![C::text("receipt"), C::text("name"), C::text("value")], vec!["receipt".into(), "name".into()]),
        TableDeclaration::new("store_identity", vec![C::int("slot"), C::text("first_commit")], vec!["slot".into()]),
        TableDeclaration::new("holds", vec![C::text("holder"), C::text("name"), C::text("what"), C::text("id"), C::int("serial")], vec!["holder".into(), "name".into(), "what".into(), "id".into()]),
    ];
    Db::open(path, &SchemaDeclaration::new("ccjin", 22, tables), mode, &cjin_store_db::db_options().unwrap()).unwrap()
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

#[test]
fn opening_env_encoded_blob_rewrites_only_environment_rows() {
    use TypedValue::{Blob, Int};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        rows.insert("input_blocks", [
            ("id".into(), Int(77)),
            ("data".into(), Blob(br#"[["env","SECRET_A","abc"],["file","src/a.rs","unchanged"]]"#.to_vec())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let db = raw(&path, OpenMode::ReadOnly);
    let blocks = db.read(|rows| rows.query("input_blocks", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].get("id"), Some(&Int(77)));
    assert_eq!(blocks[0].get("data"), Some(&Blob(br#"[["env","SECRET_A","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"],["file","src/a.rs","unchanged"]]"#.to_vec())));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "input block 77");
    assert_eq!(unread[0].kind, cjin_store::UnreadKind::EnvDigestRewritten { variable: "SECRET_A".into() });
    let line = unread[0].to_string();
    assert!(!line.contains("abc") && !line.contains("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
}

#[test]
fn opening_env_build_blob_remains_readable_after_prune() {
    use cjin_rows::Row;
    use cjin_store::{BuildReads, Live, Prune};
    use TypedValue::{Blob, Int, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        rows.insert("crate_builds", [
            ("unit".into(), Text("unit".into())), ("artifact".into(), Text("artifact".into())),
            ("time".into(), Text("2999-01-01T00:00:00Z".into())),
            ("reads".into(), Blob(br#"[["env","MODE","-"],["wt","src/a.rs","unchanged"]]"#.to_vec())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    store.prune_all(&Prune { versions: vec![], live: Some(Live { folders: vec![], commits: vec![] }) }).unwrap();
    assert_eq!(store.build_reads("unit", "artifact"), Ok(Some(vec![
        Row::new("env", "MODE", "unset"), Row::new("wt", "src/a.rs", "unchanged"),
    ])));
    let db = raw(&path, OpenMode::ReadOnly);
    let builds = db.read(|rows| rows.query("crate_builds", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(builds.len(), 1);
    assert_eq!(builds[0].get("reads"), Some(&Blob(br#"[["env","MODE","unset"],["wt","src/a.rs","unchanged"]]"#.to_vec())));
}

fn run() -> SavedRun<'static> {
    SavedRun {
        test: "test", key: "key", rows: &[], duration_ms: Some(1), platform: "platform", outcome: "pass",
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
        for (name, value) in [("broken", TypedValue::Blob(vec![0xff])), ("readable", TypedValue::Text("abc".into())), ("readable_blob", TypedValue::Blob(b"abc".to_vec()))] {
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
    assert_eq!(value("readable_blob"), Some(&TypedValue::Text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 3, "{unread:?}");
    for variable in ["broken", "readable", "readable_blob"] {
        let kind = cjin_store::UnreadKind::EnvDigestRewritten { variable: variable.into() };
        assert_eq!(unread.iter().filter(|item| item.name == "receipt" && item.kind == kind).count(), 1, "{unread:?}");
    }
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
    assert_eq!(unread[0].name, "group-owner");
    assert_eq!(unread[0].kind, cjin_store::UnreadKind::EnvDigestRewritten { variable: "GROUP_VARIABLE".into() });
    let db = raw(&path, OpenMode::ReadOnly);
    let rows = db.read(|rows| rows.query("groups", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows[0].get("member_hash"), Some(&Text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())));
    let line = unread[0].to_string();
    for forbidden in ["the store's environment values", "abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"] {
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
    let db = raw(&path, OpenMode::ReadOnly);
    let rows = db.read(|rows| rows.query("groups", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("member_hash"), Some(&Text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "group-owner");
    assert_eq!(unread[0].reason, "its name cannot be read");
    assert_eq!(unread[0].kind, cjin_store::UnreadKind::StoredRecord { meaning: "its value is replaced by its digest." });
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
    assert_eq!(unread[0].name, "receipt");
    assert_eq!(unread[0].kind, cjin_store::UnreadKind::EnvDigestRewritten { variable: "CALLER_VALUE".into() });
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

macro_rules! opening_env_rewrite_case {
    ($test:ident, $case:expr, $owner:expr, $table:expr, $column:expr, $count:expr) => {
        #[test]
        fn $test() {
            use TypedValue::{Int, Null, Text};

            let dir = tempfile::tempdir().unwrap();
            drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
            let path = store_path(dir.path(), "proof");
            let db = raw(&path, OpenMode::Write);
            db.write(|rows| {
                rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
                match $case {
                    "receipt" => {
                        rows.insert("receipt_caller_env", [
                            ("receipt".into(), Text("receipt-owner".into())),
                            ("name".into(), Text("TARGET_VARIABLE".into())),
                            ("value".into(), Text("abc".into())),
                        ].into()).map_err(Db::kit)?;
                    }
                    "block" => {
                        rows.insert("crate_builds", [
                            ("unit".into(), Text("build-owner".into())),
                            ("artifact".into(), Text("artifact".into())),
                            ("reads".into(), Text(r#"[["env","TARGET_VARIABLE","abc"]]"#.into())),
                            ("time".into(), Null),
                        ].into()).map_err(Db::kit)?;
                    }
                    "input" | "two_owners" => {
                        rows.insert("input_rows", [
                            ("position".into(), Int(7)), ("kind".into(), Text("env".into())),
                            ("name".into(), Text("TARGET_VARIABLE".into())), ("hash".into(), Text("abc".into())),
                        ].into()).map_err(Db::kit)?;
                        rows.insert("input_members", [
                            ("digest".into(), Text("set-key".into())), ("position".into(), Int(7)),
                        ].into()).map_err(Db::kit)?;
                        let owners: &[&str] = if $case == "input" { &["input-owner"] } else { &["z-owner", "a-owner"] };
                        for owner in owners {
                            rows.insert("input_links", [
                                ("scope".into(), Text("test".into())), ("owner".into(), Text((*owner).into())),
                                ("key".into(), Text("test-key".into())), ("digest".into(), Text("set-key".into())),
                            ].into()).map_err(Db::kit)?;
                        }
                    }
                    "row_hash" => {
                        rows.insert("row_hashes", [
                            ("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                            ("hash".into(), Text("abc".into())),
                        ].into()).map_err(Db::kit)?;
                        rows.insert("paths", [
                            ("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                            ("hash".into(), Text("abc".into())), ("test".into(), Text("path-owner".into())),
                            ("key".into(), Text("test-key".into())),
                        ].into()).map_err(Db::kit)?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            }).unwrap();
            drop(db);

            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let db = raw(&path, OpenMode::ReadOnly);
            let rows = db.read(|rows| rows.query($table, None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            let stored = rows[0].get($column).unwrap();
            let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
            let expected = if $case == "block" {
                Text(format!(r#"[["env","TARGET_VARIABLE","{digest}"]]"#))
            } else {
                Text(digest.into())
            };
            assert_eq!(stored, &expected);
            let unread = store.unread_calls();
            assert_eq!(unread.len(), $count, "{unread:?}");
            for notice in &unread {
                assert_eq!(notice.name, $owner, "{unread:?}");
                let feedback = notice.to_string();
                assert!(feedback.contains("TARGET_VARIABLE"), "{feedback}");
                assert!(feedback.contains("replaced") && feedback.contains("digest"), "{feedback}");
                assert!(!feedback.contains("abc") && !feedback.contains(digest), "{feedback}");
            }
            assert_eq!(store.unread_calls(), unread);
        }
    };
}

opening_env_rewrite_case!(opening_env_rewrite_receipt, "receipt", "receipt-owner", "receipt_caller_env", "value", 1);
opening_env_rewrite_case!(opening_env_rewrite_encoded_block, "block", "build-owner", "crate_builds", "reads", 1);
opening_env_rewrite_case!(opening_env_rewrite_input_row, "input", "input-owner", "input_rows", "hash", 1);
opening_env_rewrite_case!(opening_env_rewrite_row_hash, "row_hash", "path-owner", "row_hashes", "hash", 2);
opening_env_rewrite_case!(opening_env_rewrite_first_owner, "two_owners", "a-owner", "input_rows", "hash", 1);

#[test]
fn opening_env_rewrite_correction_absent_unreadable_name() {
    use TypedValue::{Blob, Int, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        rows.insert("input_rows", [
            ("position".into(), Int(7)), ("kind".into(), Text("env".into())),
            ("name".into(), Blob(vec![0xff])), ("hash".into(), Text("-".into())),
        ].into()).map_err(Db::kit)?;
        rows.insert("input_members", [
            ("digest".into(), Text("set-key".into())), ("position".into(), Int(7)),
        ].into()).map_err(Db::kit)?;
        rows.insert("input_links", [
            ("scope".into(), Text("test".into())), ("owner".into(), Text("input-owner".into())),
            ("key".into(), Text("test-key".into())), ("digest".into(), Text("set-key".into())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let db = raw(&path, OpenMode::ReadOnly);
    let rows = db.read(|rows| rows.query("input_rows", None, &[], None, None).map_err(Db::kit)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name"), Some(&Blob(vec![0xff])));
    assert_eq!(rows[0].get("hash"), Some(&Text("unset".into())));
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 1, "{unread:?}");
    assert_eq!(unread[0].name, "input-owner");
    assert_eq!(unread[0].reason, "its name cannot be read");
    assert_eq!(unread[0].kind, cjin_store::UnreadKind::StoredRecord { meaning: "its absent value is normalized to unset." });
}

macro_rules! opening_env_blob_case {
    ($test:ident, $table:literal, $owner:literal, $count:expr) => {
        #[test]
        fn $test() {
            use TypedValue::{Blob, Int, Text};
            let dir = tempfile::tempdir().unwrap();
            drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
            let path = store_path(dir.path(), "proof");
            let db = raw(&path, OpenMode::Write);
            db.write(|rows| {
                rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
                match $table {
                    "inventory_rows" => { rows.insert($table, [("source".into(), Text("inventory-owner".into())),
                        ("key".into(), Text("key".into())), ("kind".into(), Text("env".into())),
                        ("name".into(), Text("TARGET_VARIABLE".into())), ("hash".into(), Blob(b"abc".to_vec()))].into()).map_err(Db::kit)?; }
                    "registration_rows" => { rows.insert($table, [("test".into(), Text("test-owner".into())),
                        ("key".into(), Text("key".into())), ("kind".into(), Text("env".into())),
                        ("name".into(), Text("TARGET_VARIABLE".into())), ("hash".into(), Blob(b"abc".to_vec()))].into()).map_err(Db::kit)?; }
                    "input_rows" => {
                        rows.insert($table, [("position".into(), Int(7)), ("kind".into(), Text("env".into())),
                            ("name".into(), Text("TARGET_VARIABLE".into())), ("hash".into(), Blob(b"abc".to_vec()))].into()).map_err(Db::kit)?;
                        rows.insert("input_members", [("digest".into(), Text("set-key".into())), ("position".into(), Int(7))].into()).map_err(Db::kit)?;
                        rows.insert("input_links", [("scope".into(), Text("test".into())), ("owner".into(), Text("input-owner".into())),
                            ("key".into(), Text("key".into())), ("digest".into(), Text("set-key".into()))].into()).map_err(Db::kit)?;
                    }
                    "paths" | "row_hashes" => {
                        if $table == "row_hashes" {
                            rows.insert("row_hashes", [("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                                ("hash".into(), Blob(b"abc".to_vec()))].into()).map_err(Db::kit)?;
                        }
                        rows.insert("paths", [("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                            ("hash".into(), Blob(b"abc".to_vec())), ("test".into(), Text("path-owner".into())),
                            ("key".into(), Text("key".into()))].into()).map_err(Db::kit)?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            }).unwrap();
            drop(db);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let db = raw(&path, OpenMode::ReadOnly);
            let rows = db.read(|rows| rows.query($table, None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("hash"), Some(&Text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into())));
            let unread = store.unread_calls();
            assert_eq!(unread.len(), $count, "{unread:?}");
            for notice in unread {
                assert_eq!(notice.name, $owner);
                assert_eq!(notice.kind, cjin_store::UnreadKind::EnvDigestRewritten { variable: "TARGET_VARIABLE".into() });
            }
        }
    };
}

opening_env_blob_case!(opening_env_blob_inventory_row, "inventory_rows", "inventory-owner", 1);
opening_env_blob_case!(opening_env_blob_registration_row, "registration_rows", "test-owner", 1);
opening_env_blob_case!(opening_env_blob_input_row, "input_rows", "input-owner", 1);
opening_env_blob_case!(opening_env_blob_row_hash, "row_hashes", "path-owner", 2);
opening_env_blob_case!(opening_env_blob_path, "paths", "path-owner", 1);

macro_rules! opening_env_absent_case {
    ($test:ident, $table:literal, $owner:literal, $row_hash:expr) => {
        #[test]
        fn $test() {
            use TypedValue::{Int, Text};
            let dir = tempfile::tempdir().unwrap();
            drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
            let path = store_path(dir.path(), "proof");
            let db = raw(&path, OpenMode::Write);
            db.write(|rows| {
                rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
                if $table == "input_rows" {
                    rows.insert("input_rows", [("position".into(), Int(7)), ("kind".into(), Text("env".into())),
                        ("name".into(), Text("TARGET_VARIABLE".into())), ("hash".into(), Text("-".into()))].into()).map_err(Db::kit)?;
                    rows.insert("input_members", [("digest".into(), Text("set-key".into())), ("position".into(), Int(7))].into()).map_err(Db::kit)?;
                    rows.insert("input_links", [("scope".into(), Text("test".into())), ("owner".into(), Text("input-owner".into())),
                        ("key".into(), Text("test-key".into())), ("digest".into(), Text("set-key".into()))].into()).map_err(Db::kit)?;
                } else {
                    if $row_hash {
                        rows.insert("row_hashes", [("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                            ("hash".into(), Text("-".into()))].into()).map_err(Db::kit)?;
                    }
                    rows.insert("paths", [("kind".into(), Text("env".into())), ("name".into(), Text("TARGET_VARIABLE".into())),
                        ("hash".into(), Text("-".into())), ("test".into(), Text("path-owner".into())),
                        ("key".into(), Text("test-key".into()))].into()).map_err(Db::kit)?;
                }
                Ok(())
            }).unwrap();
            drop(db);
            let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
            let db = raw(&path, OpenMode::ReadOnly);
            let rows = db.read(|rows| rows.query($table, None, &[], None, None).map_err(Db::kit)).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].get("hash"), Some(&Text("unset".into())));
            let unread = store.unread_calls();
            assert_eq!(unread.len(), if $row_hash { 2 } else { 1 }, "{unread:?}");
            for notice in &unread {
                assert_eq!(notice.name, $owner);
                assert_eq!(notice.reason, "TARGET_VARIABLE");
                assert_eq!(notice.kind, cjin_store::UnreadKind::StoredRecord { meaning: "its absent value is normalized to unset." });
            }
            if $row_hash {
                let paths = db.read(|rows| rows.query("paths", None, &[], None, None).map_err(Db::kit)).unwrap();
                assert_eq!(paths.len(), 1);
                assert_eq!(paths[0].get("hash"), Some(&Text("unset".into())));
            }
        }
    };
}

opening_env_absent_case!(opening_env_absent_input_row, "input_rows", "input-owner", false);
opening_env_absent_case!(opening_env_absent_row_hash, "row_hashes", "path-owner", true);
opening_env_absent_case!(opening_env_absent_path, "paths", "path-owner", false);

#[test]
fn opening_env_rewrite_correction_unreadable_row_hash_names_reached_owner() {
    use TypedValue::{Blob, Int, Text};

    let dir = tempfile::tempdir().unwrap();
    drop(open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap());
    let path = store_path(dir.path(), "proof");
    let db = raw(&path, OpenMode::Write);
    db.write(|rows| {
        rows.insert("env_digest_pending", [("slot".into(), Int(0))].into()).map_err(Db::kit)?;
        for name in [0xff, 0xfe] {
            rows.insert("row_hashes", [
                ("kind".into(), Text("env".into())), ("name".into(), Blob(vec![name])),
                ("hash".into(), Text("-".into())),
            ].into()).map_err(Db::kit)?;
        }
        rows.insert("paths", [
            ("kind".into(), Text("env".into())), ("name".into(), Blob(vec![0xff])),
            ("hash".into(), Text("-".into())), ("test".into(), Text("path-owner".into())),
            ("key".into(), Text("test-key".into())),
        ].into()).map_err(Db::kit)?;
        Ok(())
    }).unwrap();
    drop(db);

    let store = open_store(dir.path(), "proof", "proof", OpenMode::Write).unwrap();
    let unread = store.unread_calls();
    assert_eq!(unread.len(), 3, "{unread:?}");
    for (owner, count) in [("path-owner", 2), ("the store's environment values", 1)] {
        assert_eq!(unread.iter().filter(|notice| notice.name == owner).count(), count, "{unread:?}");
    }
    for notice in &unread {
        assert_eq!(notice.reason, "its name cannot be read");
        assert_eq!(notice.kind, cjin_store::UnreadKind::StoredRecord { meaning: "its absent value is normalized to unset." });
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
    store.save_run(&run(), &[]).unwrap();
    store.close_call(Some(&Holder { folder, commit: None, results: vec![], receipts: vec![], listings: vec![] })).unwrap();
    let lines: Vec<_> = store.unread_calls().iter().map(ToString::to_string).collect();
    assert!(lines.iter().any(|line| line == "a hold Jin cannot read (its order cannot be read); it holds nothing"), "{lines:?}");
}
