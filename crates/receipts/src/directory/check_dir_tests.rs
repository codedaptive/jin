use std::path::{Path, PathBuf};

use super::check_dir;

#[test]
fn a_check_has_its_own_folder_under_the_directory() {
    assert_eq!(check_dir(Path::new("/repo"), "unit"), PathBuf::from("/repo/validation/tensile/unit"));
}

#[test]
fn two_checks_have_two_folders() {
    assert_ne!(check_dir(Path::new("/repo"), "unit"), check_dir(Path::new("/repo"), "lint"));
}
