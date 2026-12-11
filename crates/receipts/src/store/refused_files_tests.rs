use std::path::PathBuf;

use crate::receipt::ReceiptFileError;

use super::{IndexedFile, ReceiptsMode, Store, StoreIndex};

fn file(name: &str, outcome: Result<String, ReceiptFileError>) -> IndexedFile {
    IndexedFile { path: PathBuf::from(format!("/repo/validation/jin/unit/{name}")), stamp: None, outcome }
}

#[test]
fn the_files_that_are_not_receipts_in_path_order() {
    let not_json = ReceiptFileError::NotJson { path: PathBuf::from("/repo/validation/jin/unit/b.json") };
    let unreadable =
        ReceiptFileError::Io { path: PathBuf::from("/repo/validation/jin/unit/d.json"), error: "denied".into() };
    let index = StoreIndex {
        files: vec![
            file("a.json", Ok("1111111111111111".into())),
            file("b.json", Err(not_json.clone())),
            file("c.json", Ok("2222222222222222".into())),
            file("d.json", Err(unreadable.clone())),
        ],
        ..StoreIndex::default()
    };
    let store =
        Store { root: PathBuf::from("/repo"), base: PathBuf::from("/repo/.jin"), index, mode: ReceiptsMode::Shared };
    assert_eq!(store.refused_files(), vec![not_json, unreadable]);
    let empty = Store {
        root: PathBuf::from("/repo"),
        base: PathBuf::from("/repo/.jin"),
        index: StoreIndex::default(),
        mode: ReceiptsMode::Shared,
    };
    assert!(empty.refused_files().is_empty());
}
