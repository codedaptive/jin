use std::path::{Path, PathBuf};

use super::store_check_dir;

#[test]
fn store_check_dir_is_one_folder_under_receipts() {
    let base = Path::new("/repo/.tensile");
    assert_eq!(store_check_dir(base, "unit"), PathBuf::from("/repo/.tensile/receipts/unit"));
    let long = store_check_dir(base, &format!("cargo test --manifest-path a/b {}", "x".repeat(250)));
    assert_eq!(long.parent(), Some(Path::new("/repo/.tensile/receipts")));
}
