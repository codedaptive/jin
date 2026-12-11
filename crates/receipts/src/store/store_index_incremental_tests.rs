//! An open answers with every receipt of the directory as it stands on every platform. Where a file has a stamp,
//! which is unix (`stamp_of`), an open also reads only new or changed receipts once the store settles; elsewhere
//! every open reads every directory file again (load_index_tests.rs,
//! `without_a_stamp_each_load_reads_every_directory_file_again`), so the parse counts are checked on unix only.

use std::fs;
#[cfg(unix)]
use std::path::Path;

use tempfile::TempDir;

use crate::directory::test_receipt;
use crate::receipt::{RECEIPT_TEXT_PARSES, Verdict};

use super::open_store;

/// Builds the index afresh until an open after it parses no receipt. A file stamped in the same file-system clock
/// tick as the index's build time is racy, and an open that finds nothing changed reads it again without saving, so
/// it stays racy. With no index an open saves one with a new build time, so each round removes `index.json` and opens:
/// once the clock has passed every file's tick, the following open reads nothing. On a nanosecond clock the first
/// round settles, on a coarse one a later one does. Bounded, so a store that never settles fails the test instead of
/// hanging it.
#[cfg(unix)]
fn settle(repo: &Path) {
    for _ in 0..1000 {
        fs::remove_file(repo.join(".jin/index.json")).unwrap();
        open_store(repo).unwrap();
        let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
        open_store(repo).unwrap();
        if RECEIPT_TEXT_PARSES.with(|c| c.get()) == before {
            return;
        }
    }
    panic!("the store did not settle in 1000 rebuilds");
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
    #[cfg(unix)]
    settle(repo.path());

    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    if cfg!(unix) {
        assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 0, "unchanged");
    }
    assert_eq!(store.receipts("unit").len(), 300);

    let (added, _) = test_receipt("unit", "linux-x86_64", 300, Verdict::Proven, &["a"]);
    fs::write(folder.join(format!("{}.json", added.receipt.id)), &added.text).unwrap();
    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    if cfg!(unix) {
        // Read once to find the change, and again after the clock taken for the index it saves.
        assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 2, "one added");
    }
    assert!(store.receipts("unit").iter().any(|r| r.receipt.id == added.receipt.id));
    #[cfg(unix)]
    settle(repo.path());

    fs::remove_file(folder.join(format!("{}.json", ids[0]))).unwrap();
    let before = RECEIPT_TEXT_PARSES.with(|c| c.get());
    let store = open_store(repo.path()).unwrap();
    if cfg!(unix) {
        assert_eq!(RECEIPT_TEXT_PARSES.with(|c| c.get()) - before, 0, "one removed");
    }
    assert!(!store.receipts("unit").iter().any(|r| r.receipt.id == ids[0]));
}
