// codechi:test zit
use super::is_top;
use std::path::PathBuf;

#[test]
fn matches_only_names_of_the_same_folder() {
    let here = std::env::current_dir().unwrap();
    let invalid = PathBuf::from("/no-such-jin/\0repo");
    let temp = tempfile::tempdir().unwrap();
    let absent_parent = temp.path().join("missing");
    let absent_child = absent_parent.join("child");
    for (folder, top, expected) in [
        ("/no-such-jin/\0repo", invalid.clone(), true),
        ("/no-such-jin/\0other", invalid, false),
        ("no-such-jin", here.join("no-such-jin"), true),
        (absent_child.to_str().unwrap(), absent_parent, false),
    ] {
        assert_eq!(is_top(folder, &top), expected, "{folder:?} {top:?}");
    }
}

#[cfg(unix)]
#[test]
fn matches_real_symlink_aliases_in_both_directions() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("target");
    let alias = temp.path().join("alias");
    let other = temp.path().join("other");
    std::fs::create_dir(&target).unwrap();
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&target, &alias).unwrap();

    for (folder, top, expected) in [
        (&alias, &target, true),
        (&target, &alias, true),
        (&alias, &other, false),
    ] {
        assert_eq!(is_top(folder.to_str().unwrap(), top), expected, "{folder:?} {top:?}");
    }
}
