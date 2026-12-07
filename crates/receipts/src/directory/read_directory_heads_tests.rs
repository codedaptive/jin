use std::collections::BTreeMap;
use std::fs;

use tempfile::TempDir;

use crate::receipt::{seal_receipt, ReceiptFileError, ReceiptHead, Verdict};
use super::{read_directory, read_directory_heads, test_receipt, DirectoryHeads};

#[test]
fn read_directory_heads_keeps_lean_receipts_in_order_and_the_same_refusals() {
    let empty = TempDir::new().unwrap();
    assert_eq!(read_directory_heads(empty.path()), DirectoryHeads::default(), "no directory");

    let repo = TempDir::new().unwrap();
    let top = repo.path().join("validation/jin");
    let mut expected = Vec::new();
    for (check, verdict) in [("lint", Verdict::Failed), ("unit", Verdict::Proven)] {
        let (fixture, _) = test_receipt(check, "linux-x86_64", 1, verdict, &["a"]);
        let mut receipt = fixture.receipt;
        receipt.code.files = BTreeMap::from([
            ("src/a.rs".into(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
            ("src/b.rs".into(), "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into()),
        ]);
        let sealed = seal_receipt(receipt);
        let folder = top.join(check);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
        let mut without_files = sealed.receipt;
        without_files.code.files = BTreeMap::new();
        expected.push(ReceiptHead { without_files, folder });
    }
    let broken = top.join("unit/0000000000000000.json");
    fs::write(&broken, "{ half").unwrap();

    let listing = read_directory_heads(repo.path());
    assert_eq!(listing.heads, expected);
    let full = read_directory(repo.path());
    assert_eq!(listing.heads.iter().map(|head| &head.without_files.id).collect::<Vec<_>>(),
        full.receipts.iter().map(|receipt| &receipt.id).collect::<Vec<_>>());
    assert_eq!(listing.refused, vec![ReceiptFileError::NotJson { path: broken }]);
    assert_eq!(listing.refused, full.refused);
}
