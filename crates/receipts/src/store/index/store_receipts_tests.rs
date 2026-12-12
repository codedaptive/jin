use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{seal_full_receipt, seal_receipt, FullReceipt, ReceiptFileError, RunScope, Verdict};

use super::{store_receipts, RefusedCopy};

#[test]
fn no_store_folder_has_no_receipts() {
    let base = TempDir::new().unwrap();
    let (receipts, refused, _) = store_receipts(base.path());
    assert!(receipts.is_empty());
    assert!(refused.is_empty());
}

#[test]
fn a_receipt_comes_back_without_its_files_with_its_scope_and_not_in_the_directory() {
    let base = TempDir::new().unwrap();
    let (plain, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let mut with_files = plain.receipt;
    with_files.code.files = BTreeMap::from([("src/a.rs".to_owned(), "d1".to_owned())]);
    let sealed = crate::receipt::legacy_with_files(seal_receipt(with_files));
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    fs::write(folder.join(format!("{}.scope", sealed.receipt.id)), "\"no check file\"").unwrap();
    let (stored, refused, _) = store_receipts(base.path());
    let mut expected = sealed.receipt.clone();
    expected.code.files = BTreeMap::new();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].receipt, expected);
    assert_eq!(stored[0].scope, RunScope::NoCheckFile);
    assert!(!stored[0].in_directory);
    assert!(refused.is_empty());
}

#[test]
fn a_receipt_without_its_scope_counts_as_failed() {
    let base = TempDir::new().unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    assert_eq!(store_receipts(base.path()).0[0].scope, RunScope::Failed);
}

#[test]
fn a_file_that_is_not_a_receipt_is_refused_by_folder_and_id() {
    let base = TempDir::new().unwrap();
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("0000000000000000.json");
    fs::write(&path, "{ half").unwrap();
    let (receipts, refused, _) = store_receipts(base.path());
    assert!(receipts.is_empty());
    assert_eq!(refused, vec![RefusedCopy {
        check_folder: "unit".into(),
        id: "0000000000000000".into(),
        error: ReceiptFileError::NotJson { path },
    }]);
}

#[test]
fn a_store_receipt_that_names_others_comes_back_with_its_replaces_by_id() {
    let base = TempDir::new().unwrap();
    let (plain, _) = test_receipt("unit", "linux-x86_64", 2, Verdict::Proven, &["a"]);
    let naming = seal_full_receipt(FullReceipt {
        receipt: plain.receipt,
        numbers: vec![],
        reproduces: None,
        replaces: vec!["0000000000000001".to_owned()],
        settles: vec![],
        skipped_tests: vec![],
        not_counted: false,
    })
    .unwrap();
    let (silent, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    for sealed in [&naming, &silent] {
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    }
    let (receipts, _, replaces) = store_receipts(base.path());
    assert_eq!(receipts.len(), 2);
    assert_eq!(replaces, BTreeMap::from([(naming.receipt.id.clone(), vec!["0000000000000001".to_owned()])]));
}
