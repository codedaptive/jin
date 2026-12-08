use std::fs;

use tempfile::TempDir;

use crate::receipt::{ReceiptFileError, Verdict};

use super::{read_receipt_head, test_receipt};

#[test]
fn read_receipt_head_reads_a_receipt_and_names_why_another_file_is_not_one() {
    let dir = TempDir::new().unwrap();
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["a"]);
    let receipt = dir.path().join(format!("{}.json", sealed.receipt.id));
    fs::write(&receipt, &sealed.text).unwrap();
    let junk = dir.path().join("0000000000000000.json");
    fs::write(&junk, "nope").unwrap();
    let missing = dir.path().join("1111111111111111.json");

    let head = read_receipt_head(&receipt).unwrap();
    assert_eq!(head.without_files.id, sealed.receipt.id);
    assert_eq!(head.folder, dir.path());
    assert!(matches!(read_receipt_head(&missing), Err(ReceiptFileError::Io { path, .. }) if path == missing));
    assert_eq!(read_receipt_head(&junk).unwrap_err(), ReceiptFileError::NotJson { path: junk });
}
