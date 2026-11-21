use std::fs;

use tempfile::TempDir;

use crate::receipt::{ReceiptFileError, Verdict};

use super::{read_directory, test_receipt};

#[test]
fn no_directory_is_an_empty_listing() {
    let repo = TempDir::new().unwrap();
    assert_eq!(read_directory(repo.path()), Default::default());
}

#[test]
fn receipts_of_every_check_are_read_and_other_files_skipped() {
    let repo = TempDir::new().unwrap();
    let (unit, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let (lint, _) = test_receipt("lint", "linux-x86_64", 2, Verdict::Failed, &["b"]);
    let top = repo.path().join("validation/tensile");
    for (check, sealed) in [("unit", &unit), ("lint", &lint)] {
        fs::create_dir_all(top.join(check)).unwrap();
        fs::write(top.join(check).join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
    }
    fs::write(top.join("unit/tests-0011.txt"), "a\n").unwrap();
    fs::write(top.join("unit/.draft.json"), "not a receipt").unwrap();
    fs::write(top.join("unit/notes.md"), "notes").unwrap();
    fs::write(top.join("stray.json"), "not a receipt").unwrap();

    let listing = read_directory(repo.path());
    let mut ids: Vec<_> = listing.receipts.iter().map(|receipt| receipt.id.clone()).collect();
    ids.sort();
    let mut expected = vec![unit.receipt.id.clone(), lint.receipt.id.clone()];
    expected.sort();
    assert_eq!(ids, expected);
    assert!(listing.refused.is_empty());
}

#[test]
fn a_file_that_is_not_a_receipt_is_refused_and_named() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/tensile/unit");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("0000000000000000.json"), "{ half").unwrap();
    let listing = read_directory(repo.path());
    assert!(listing.receipts.is_empty());
    assert_eq!(listing.refused, vec![ReceiptFileError::NotJson { path: folder.join("0000000000000000.json") }]);
}
