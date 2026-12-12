use std::fs;

use tempfile::TempDir;

use crate::receipt::ReceiptFileError;

use super::{open_store, RefusedCopy};

#[test]
fn each_store_copy_that_is_not_a_receipt_is_reported() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join(".jin/receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("0000000000000000.json");
    fs::write(&path, "{ half").unwrap();
    fs::write(folder.join("notes.md"), "not read").unwrap();
    let refused = open_store(repo.path()).unwrap().refused_copies();
    assert_eq!(refused, vec![RefusedCopy {
        check_folder: "unit".into(),
        id: "0000000000000000".into(),
        error: ReceiptFileError::NotJson { path },
    }]);
}

#[test]
fn a_clean_store_refuses_no_copy() {
    let repo = TempDir::new().unwrap();
    assert!(open_store(repo.path()).unwrap().refused_copies().is_empty());
}
