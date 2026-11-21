use std::path::{Path, PathBuf};

use super::directory_root;

#[test]
fn the_directory_is_validation_tensile_at_the_top() {
    assert_eq!(directory_root(Path::new("/repo")), PathBuf::from("/repo/validation/tensile"));
}
