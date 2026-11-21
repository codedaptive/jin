use std::fs;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RunScope, Verdict};

use super::store_receipts;

#[test]
fn no_store_folder_has_no_receipts() {
    let base = TempDir::new().unwrap();
    assert!(store_receipts(base.path()).is_empty());
}

#[test]
fn a_receipt_comes_back_with_its_scope_and_not_in_the_directory() {
    let base = TempDir::new().unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    fs::write(folder.join(format!("{}.scope", sealed.receipt.id)), "\"no check file\"").unwrap();
    let stored = store_receipts(base.path());
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].receipt, sealed.receipt);
    assert_eq!(stored[0].scope, RunScope::NoCheckFile);
    assert!(!stored[0].in_directory);
}

#[test]
fn a_receipt_without_its_scope_counts_as_failed() {
    let base = TempDir::new().unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    assert_eq!(store_receipts(base.path())[0].scope, RunScope::Failed);
}

#[test]
fn a_file_that_is_not_a_receipt_is_skipped() {
    let base = TempDir::new().unwrap();
    let folder = base.path().join("receipts/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("0000000000000000.json"), "{ half").unwrap();
    assert!(store_receipts(base.path()).is_empty());
}
