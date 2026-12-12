use std::path::Path;

use checks::Kind;

use super::check_folder::check_folder;
use super::test_check::check;

#[test]
fn check_folder_is_the_declaring_folder_under_the_repository_root() {
    for (file, expected) in [
        ("jin.toml", "/repo"),
        ("sub/jin.toml", "/repo/sub"),
        ("a/b/jin.toml", "/repo/a/b"),
    ] {
        let mut declared = check(Kind::Command, None, &["make"]);
        declared.file = file.into();
        assert_eq!(check_folder(&declared, Path::new("/repo")), Path::new(expected), "{file}");
    }
}
