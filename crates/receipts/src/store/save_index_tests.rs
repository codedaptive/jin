use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::receipt::ReceiptFileError;

use super::{save_index, FileStamp, IndexedFile, StoreIndex};

fn index() -> StoreIndex {
    StoreIndex {
        version: StoreIndex::VERSION,
        files: vec![IndexedFile {
            path: PathBuf::from("/repo/validation/jin/unit/x.json"),
            stamp: Some(FileStamp { size: 4, mtime_ns: 10, ctime_ns: 11, dev: 1, ino: 2 }),
            outcome: Err(ReceiptFileError::NotJson { path: PathBuf::from("/repo/validation/jin/unit/x.json") }),
        }],
        receipts: Vec::new(),
        refused_copies: Vec::new(),
        replaces: BTreeMap::from([("1111111111111111".into(), vec!["0000000000000000".into()])]),
        built_at_ns: Some(12),
    }
}

#[test]
fn the_saved_index_reads_back_with_its_build_time() {
    let base = TempDir::new().unwrap();
    save_index(base.path(), &index()).unwrap();
    let back: StoreIndex = serde_json::from_slice(&fs::read(base.path().join("index.json")).unwrap()).unwrap();
    assert_eq!(back, index());
}

#[test]
fn an_index_that_cannot_be_written_is_an_error() {
    let dir = TempDir::new().unwrap();
    let base = dir.path().join("a file");
    fs::write(&base, "").unwrap();
    assert!(save_index(&base, &index()).is_err());
}
