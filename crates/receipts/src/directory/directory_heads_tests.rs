use std::path::PathBuf;

use crate::receipt::{ReceiptFileError, ReceiptHead, Verdict};
use super::{test_receipt, DirectoryHeads};

#[test]
fn directory_heads_defaults_empty_and_holds_its_values() {
    let empty = DirectoryHeads::default();
    assert!(empty.heads.is_empty());
    assert!(empty.refused.is_empty());
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 1, Verdict::Proven, &[]);
    let folder = PathBuf::from("validation/jin/unit");
    let head = ReceiptHead { without_files: sealed.receipt, folder, replaces: Vec::new() };
    let refused = ReceiptFileError::NotJson { path: PathBuf::from("validation/jin/unit/bad.json") };
    let listing = DirectoryHeads { heads: vec![head.clone()], refused: vec![refused.clone()] };
    assert_eq!(listing.heads, vec![head]);
    assert_eq!(listing.refused, vec![refused]);
    assert_eq!(listing.clone(), listing);
}
