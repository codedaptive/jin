// codechi:test zit
use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_store::OpenError;
use cjin_store_db::{open_store, store_path};
use std::fs;

#[test]
fn non_sqlite_store_is_unreadable_without_changing_bytes() {
    let long: &[u8] = b"this is not a sqlite database, just some words padded past sixteen bytes";
    let short: &[u8] = b"abc";
    let mut failed = Vec::new();
    for (label, mode, bytes) in [
        ("write long", Write, Some(long)),
        ("read-only long", ReadOnly, Some(long)),
        ("write short", Write, Some(short)),
        ("read-only short", ReadOnly, Some(short)),
        ("read-only missing", ReadOnly, None),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = store_path(dir.path(), "proof");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if let Some(bytes) = bytes {
            fs::write(&path, bytes).unwrap();
        }
        match (bytes, open_store(dir.path(), "proof", "proof", mode)) {
            (Some(_), Err(OpenError::Unreadable(why))) => {
                if !why.contains(path.to_string_lossy().as_ref()) {
                    failed.push(format!("{label}: store path missing from {why:?}"));
                }
                if why.contains("key") {
                    failed.push(format!("{label}: misleading key in {why:?}"));
                }
            }
            (None, Err(OpenError::Missing(_))) => {}
            (Some(_), Err(error)) => failed.push(format!("{label}: expected Unreadable, got {error:?}")),
            (None, Err(error)) => failed.push(format!("{label}: expected Missing, got {error:?}")),
            (_, Ok(_)) => failed.push(format!("{label}: expected an error, got success")),
        }
        if let Some(bytes) = bytes {
            match fs::read(&path) {
                Ok(actual) if actual == bytes => {}
                result => failed.push(format!("{label}: store bytes changed: {result:?}")),
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn non_sqlite_store_with_key_beside_keeps_the_key_reason() {
    let bytes = b"this is not a sqlite database, just some words padded past sixteen bytes";
    let mut failed = Vec::new();
    for (label, mode) in [("write key directory", Write), ("read-only key directory", ReadOnly)] {
        let dir = tempfile::tempdir().unwrap();
        let path = store_path(dir.path(), "proof");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        fs::create_dir(path.parent().unwrap().join("db.key")).unwrap();
        match open_store(dir.path(), "proof", "proof", mode) {
            Err(OpenError::Unreadable(why)) => {
                if !why.contains("db.key") || why.contains("is not a store") {
                    failed.push(format!("{label}: expected key reason, got {why:?}"));
                }
            }
            Err(error) => failed.push(format!("{label}: expected Unreadable, got {error:?}")),
            Ok(_) => failed.push(format!("{label}: expected Unreadable, got success")),
        }
        match fs::read(&path) {
            Ok(actual) if actual == bytes => {}
            result => failed.push(format!("{label}: store bytes changed: {result:?}")),
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
