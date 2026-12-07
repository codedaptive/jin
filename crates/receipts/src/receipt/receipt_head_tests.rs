use std::path::PathBuf;

use super::{fixture_receipt::fixture_receipt, ReceiptHead};

#[test]
fn receipt_head_holds_its_receipt_and_folder_and_clones_equal() {
    let receipt = fixture_receipt();
    let folder = PathBuf::from("validation/jin/unit");
    let head = ReceiptHead { without_files: receipt.clone(), folder: folder.clone() };
    assert_eq!(head.without_files, receipt);
    assert_eq!(head.folder, folder);
    assert_eq!(head.clone(), head);
}
