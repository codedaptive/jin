use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::{open_store, PublishError, Published};

/// A log with multibyte text and bytes that are not UTF-8, so a copy that decodes or re-encodes it shows.
const LOG: &[u8] = b"running 2 tests\ncaf\xc3\xa9 \xe2\x9c\x93\n\xff\xfe\x00 raw\n";

/// Every file below `root`, by its path relative to `root`, with its bytes; `index.json`'s `fingerprint` is dropped,
/// since it hashes the directory files' modification times, which differ between two repositories.
fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            let mut bytes = fs::read(&path).unwrap();
            if path.file_name().is_some_and(|name| name == "index.json") {
                let mut index: Value = serde_json::from_slice(&bytes).unwrap();
                index.as_object_mut().unwrap().remove("fingerprint");
                bytes = serde_json::to_vec(&index).unwrap();
            }
            files.insert(path.strip_prefix(root).unwrap().to_path_buf(), bytes);
        }
    }
    files
}

#[test]
fn the_path_form_keeps_what_the_bytes_form_keeps_with_the_log_copied_from_the_file() {
    // Each row: case, the scope passed, whether the receipt goes to the directory.
    let rows = [
        ("a whole run, shared", RunScope::Whole, true),
        ("a reproduce run, store only", RunScope::Reproduce, false),
        ("a failed-tests run, store only", RunScope::Failed, false),
    ];
    for (case, scope, shared) in rows {
        let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Failed, &["t::a"]);
        let results = json!({"t::a": "failed"});
        let from_bytes = TempDir::new().unwrap();
        let from_path = TempDir::new().unwrap();
        let source = TempDir::new().unwrap();
        let log_path = source.path().join("run.log");
        fs::write(&log_path, LOG).unwrap();

        let by_bytes = open_store(from_bytes.path()).unwrap().publish(&sealed, &names, scope, LOG, &results).unwrap();
        let by_path =
            open_store(from_path.path()).unwrap().publish_log_path(&sealed, &names, scope, &log_path, &results).unwrap();

        let expected = Published { shared, removed: Vec::new() };
        assert_eq!((&by_bytes, &by_path), (&expected, &expected), "{case}");
        let base = from_path.path().join(".jin");
        assert_eq!(fs::read(base.join(format!("logs/{}.log", sealed.receipt.id))).unwrap(), LOG, "{case}");
        assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0, "{case}");
        for part in [".jin", "validation/jin"] {
            assert_eq!(tree(&from_path.path().join(part)), tree(&from_bytes.path().join(part)), "{case}: {part}");
        }
        assert_eq!(from_path.path().join("validation/jin").exists(), shared, "{case}");
    }
}

#[test]
fn a_log_path_that_cannot_be_opened_is_an_io_error_and_no_log_is_kept() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t::a"]);
    let missing = repo.path().join("no such.log");
    let error = store.publish_log_path(&sealed, &names, RunScope::Whole, &missing, &json!({})).unwrap_err();
    assert!(matches!(error, PublishError::Io(_)), "{error:?}");
    let id = &sealed.receipt.id;
    let base = repo.path().join(".jin");
    assert!(base.join(format!("receipts/unit/{id}.json")).exists());
    assert!(!base.join(format!("logs/{id}.log")).exists());
    assert!(!repo.path().join("validation").exists());
    assert_eq!(fs::read_dir(base.join("tmp")).unwrap().count(), 0);
}
