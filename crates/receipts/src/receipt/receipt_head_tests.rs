use std::path::PathBuf;

use super::{fixture_receipt::fixture_receipt, ReceiptHead};

#[test]
fn receipt_head_holds_its_receipt_folder_and_replaces_and_clones_equal() {
    let receipt = fixture_receipt();
    let folder = PathBuf::from("validation/jin/unit");
    let replaces = vec!["0123456789abcdef".to_owned()];
    let head = ReceiptHead { without_files: receipt.clone(), folder: folder.clone(), replaces: replaces.clone() };
    assert_eq!(head.without_files, receipt);
    assert_eq!(head.folder, folder);
    assert_eq!(head.replaces, replaces);
    assert_eq!(head.clone(), head);
}
