use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::directory::test_receipt;
use crate::receipt::{ReceiptFileError, RunScope, StoredReceipt, Verdict};

use super::{same_entries, FileStamp, IndexedFile, RefusedCopy, StoreIndex};

/// The stamp `index()`'s one file carries.
const STAMP: FileStamp = FileStamp { size: 10, mtime_ns: 500, ctime_ns: 500, dev: 1, ino: 7 };

/// One stamped file that reads as a receipt, its receipt, no store copy, no `replaces`, built at 1000.
fn index() -> StoreIndex {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t"]);
    StoreIndex {
        version: StoreIndex::VERSION,
        files: vec![IndexedFile {
            path: PathBuf::from("a.json"),
            stamp: Some(STAMP),
            outcome: Ok(sealed.receipt.id.clone()),
        }],
        receipts: vec![StoredReceipt { receipt: sealed.receipt, scope: RunScope::Whole, in_directory: true }],
        built_at_ns: Some(1000),
        ..StoreIndex::default()
    }
}

#[test]
fn same_entries_leaves_out_only_the_version_and_the_build_time() {
    let mut other_receipt = index();
    other_receipt.receipts[0].scope = RunScope::Failed;
    let mut other_stamp = index();
    other_stamp.files[0].stamp = Some(FileStamp { mtime_ns: 501, ..STAMP });
    let mut other_outcome = index();
    other_outcome.files[0].outcome = Ok("ffffffffffffffff".to_owned());
    // Each row: case, the index compared with `index()`, same entries.
    let rows = [
        ("built_at_ns differs", StoreIndex { built_at_ns: Some(2000), ..index() }, true),
        ("version differs", StoreIndex { version: 2, ..index() }, true),
        ("files differ", StoreIndex { files: Vec::new(), ..index() }, false),
        ("a file's stamp differs", other_stamp, false),
        ("a file's outcome differs", other_outcome, false),
        ("receipts differ", other_receipt, false),
        (
            "refused_copies differ",
            StoreIndex {
                refused_copies: vec![RefusedCopy {
                    check_folder: "unit".into(),
                    id: "0000000000000000".into(),
                    error: ReceiptFileError::NotJson { path: PathBuf::from("b.json") },
                }],
                ..index()
            },
            false,
        ),
        (
            "replaces differ",
            StoreIndex { replaces: BTreeMap::from([("a".to_owned(), vec!["b".to_owned()])]), ..index() },
            false,
        ),
    ];
    for (case, other, same) in rows {
        assert_eq!(same_entries(&index(), &other), same, "{case}");
    }
}
