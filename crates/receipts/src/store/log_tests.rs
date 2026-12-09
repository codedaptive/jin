use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::{open_store, publish_fixture};

#[test]
fn the_log_comes_back_whole_only_for_a_kept_receipt_id_of_the_right_form() {
    let repo = TempDir::new().unwrap();
    let mut store = open_store(repo.path()).unwrap();
    let (sealed, names) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (sealed, _) =
        publish_fixture(&mut store, &sealed, &names, RunScope::Whole, b"line one\nline two\n", &json!({})).unwrap();
    // Real files where the escape, empty, slash and absolute-path ids would land if joined into a path: the rows
    // for those ids pass only because the id is refused first.
    let logs = repo.path().join(".jin").join("logs");
    fs::write(repo.path().join(".jin").join("escape.log"), b"outside logs").unwrap();
    fs::write(logs.join(".log"), b"empty id").unwrap();
    fs::create_dir(logs.join("a")).unwrap();
    fs::write(logs.join("a").join("b.log"), b"nested").unwrap();
    fs::write(repo.path().join("abs.log"), b"absolute").unwrap();
    let absolute = repo.path().join("abs").to_str().unwrap().to_owned();

    let rows: Vec<(&str, String, Option<&[u8]>)> = vec![
        ("published receipt", sealed.receipt.id.clone(), Some(b"line one\nline two\n")),
        ("well formed, no log", "0123456789abcdef".to_owned(), None),
        ("escapes logs/", "../escape".to_owned(), None),
        ("absolute path", absolute, None),
        ("empty", String::new(), None),
        ("slash", "a/b".to_owned(), None),
        ("uppercase", "ABCDEF0123456789".to_owned(), None),
        ("15 hex", "0123456789abcde".to_owned(), None),
        ("17 hex", "0123456789abcdef0".to_owned(), None),
        ("NUL", "0123456789abcde\0".to_owned(), None),
    ];
    for (case, id, expected) in rows {
        assert_eq!(store.log(&id).unwrap().as_deref(), expected, "{case}");
    }

    // A log path that exists but cannot be read as a file is an error, not "no log".
    fs::create_dir(logs.join("fedcba9876543210.log")).unwrap();
    assert!(store.log("fedcba9876543210").is_err());
}
