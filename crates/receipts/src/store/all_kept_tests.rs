use std::path::{Path, PathBuf};

use crate::directory::test_receipt;
use crate::receipt::{ReceiptFileError, ReceiptHead, RunScope, StoredReceipt, Verdict};

use super::{all_kept, update_directory, DirectoryPart, FileStamp, IndexedFile, StoreIndex};

type Listing = Vec<(PathBuf, Option<FileStamp>)>;

fn path(name: &str) -> PathBuf {
    PathBuf::from(format!("validation/jin/unit/{name}.json"))
}

fn stamp(size: u64, mtime_ns: i128) -> Option<FileStamp> {
    Some(FileStamp { size, mtime_ns, ctime_ns: 500, dev: 7, ino: size })
}

fn head() -> ReceiptHead {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &["t"]);
    ReceiptHead { without_files: sealed.receipt, folder: PathBuf::from("validation/jin/unit"), replaces: Vec::new() }
}

/// `a` a receipt and `b` a file that is not one, both stamped at 500, built at 1000.
fn previous() -> StoreIndex {
    let receipt = head().without_files;
    StoreIndex {
        version: StoreIndex::VERSION,
        files: vec![
            IndexedFile { path: path("a"), stamp: stamp(10, 500), outcome: Ok(receipt.id.clone()) },
            IndexedFile { path: path("b"), stamp: stamp(20, 500), outcome: Err(ReceiptFileError::NotJson { path: path("b") }) },
        ],
        receipts: vec![StoredReceipt { receipt, scope: RunScope::Whole, in_directory: true }],
        built_at_ns: Some(1000),
        ..StoreIndex::default()
    }
}

fn listing() -> Listing {
    vec![(path("a"), stamp(10, 500)), (path("b"), stamp(20, 500))]
}

/// Whether `update_directory` reads any file of `listing` or changes the directory part (a dropped file reads
/// nothing), given `previous`'s directory part.
fn update_directory_reads(previous: &StoreIndex, listing: Listing) -> bool {
    let (in_directory, _): (Vec<_>, Vec<_>) = previous.receipts.iter().cloned().partition(|stored| stored.in_directory);
    let part = DirectoryPart { files: previous.files.clone(), receipts: in_directory, replaces: previous.replaces.clone() };
    let mut read_any = false;
    let mut read = |file: &Path| {
        read_any = true;
        if file == path("a") { Ok(head()) } else { Err(ReceiptFileError::NotJson { path: file.to_path_buf() }) }
    };
    let (_, changed) = update_directory(Some(part), previous.built_at_ns, listing, &mut read);
    read_any || changed
}

#[test]
fn all_kept_only_when_update_directory_would_read_nothing() {
    let unknown_time = StoreIndex { built_at_ns: None, ..previous() };
    let unpaired = StoreIndex { receipts: Vec::new(), ..previous() };
    let no_stamp_kept = {
        let mut index = previous();
        index.files[1].stamp = None;
        index
    };
    // Each row: case, previous, listing now, all kept.
    let rows: Vec<(&str, StoreIndex, Listing, bool)> = vec![
        ("unchanged", previous(), listing(), true),
        ("size changed", previous(), vec![(path("a"), stamp(11, 500)), (path("b"), stamp(20, 500))], false),
        ("mtime changed", previous(), vec![(path("a"), stamp(10, 1000)), (path("b"), stamp(20, 500))], false),
        ("racy kept stamp", StoreIndex { built_at_ns: Some(500), ..previous() }, listing(), false),
        ("unknown build time", unknown_time, listing(), false),
        ("no stamp now", previous(), vec![(path("a"), stamp(10, 500)), (path("b"), None)], false),
        ("no stamp kept or now", no_stamp_kept, vec![(path("a"), stamp(10, 500)), (path("b"), None)], false),
        ("one gone", previous(), vec![(path("a"), stamp(10, 500))], false),
        ("one added", previous(), [listing(), vec![(path("c"), stamp(30, 500))]].concat(), false),
        ("one renamed", previous(), vec![(path("a"), stamp(10, 500)), (path("c"), stamp(20, 500))], false),
        ("files and receipts unpaired", unpaired, listing(), false),
    ];
    for (case, previous, listing, kept) in rows {
        assert_eq!(all_kept(&previous, &listing), kept, "{case}");
        assert_eq!(update_directory_reads(&previous, listing), !kept, "{case}: update_directory agrees");
    }
}
