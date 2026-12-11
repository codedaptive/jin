use std::path::Path;

use super::run_token_folder::run_token_folder;

#[test]
fn run_token_folder_is_store_tmp() {
    assert_eq!(run_token_folder(Path::new("r")), Path::new("r").join(".jin").join("tmp"));
}
