//! An open reads only new or changed receipts, and the store settles, only where a file has a stamp, which is unix
//! (`stamp_of`); elsewhere every open reads every directory file again (load_index_tests.rs,
//! `without_a_stamp_each_load_reads_every_directory_file_again`).
#![cfg(unix)]

use std::fs;
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RECEIPT_TEXT_PARSES, Verdict};

use super::open_store;

/// Opens the store until an open parses no receipt. A file stamped in the same file-system clock
/// tick as the index's build time is racy, so each open reads it again and saves the index with a new build time,
/// until the clock passes the file's tick: on a nanosecond clock the first open settles, on a coarse one a later one
/// does. Bounded, so a store that never settles fails the test instead of hanging it.
fn settle(repo: &Path) {
    for _ in 0..1000 {
        let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
        open_store(repo).unwrap();
        if RECEIPT_TEXT_PARSES.with(|c| c.get()) == before {
            return;
        }
    }
    panic!("the store did not settle in 1000 opens");
}

#[test]
fn store_index_incremental_parses_only_new_or_changed_receipts() {
    let repo = TempDir::new().unwrap();
    let folder = repo.path().join("validation/jin/unit");
    fs::create_dir_all(&folder).unwrap();
    let mut ids = Vec::new();
    for n in 0..300 {
        let (sealed, _) = test_receipt("unit", "linux-x86_64", n, Verdict::Proven, &["a"]);
        fs::write(folder.join(format!("{}.json", sealed.receipt.id)), &sealed.text).unwrap();
        ids.push(sealed.receipt.id);
    }
    let store = open_store(repo.path()).unwrap();
    assert_eq!(store.receipts("unit").len(), 300);
    settle(repo.path());

    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 0, "unchanged");
    assert_eq!(store.receipts("unit").len(), 300);

    let (added, _) = test_receipt("unit", "linux-x86_64", 300, Verdict::Proven, &["a"]);
    fs::write(folder.join(format!("{}.json", added.receipt.id)), &added.text).unwrap();
    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 1, "one added");
    assert!(store.receipts("unit").iter().any(|r| r.receipt.id == added.receipt.id));
    settle(repo.path());

    fs::remove_file(folder.join(format!("{}.json", ids[0]))).unwrap();
    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 0, "one removed");
    assert!(!store.receipts("unit").iter().any(|r| r.receipt.id == ids[0]));
}
