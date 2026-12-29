// codechi:test zit
use super::is_top;
use std::path::PathBuf;

#[test]
fn matches_only_names_of_the_same_folder() {
    let here = std::env::current_dir().unwrap();
    let missing = PathBuf::from("/no-such-jin/repo");
    let invalid = PathBuf::from("/no-such-jin/\0repo");
    for (folder, top, expected) in [
        ("/no-such-jin/\0repo", invalid.clone(), true),
        ("/no-such-jin/\0other", invalid, false),
        ("/no-such-jin/repo/", missing.clone(), true),
        ("/no-such-jin/./repo", missing, true),
        ("no-such-jin", here.join("no-such-jin"), true),
    ] {
        assert_eq!(is_top(folder, &top), expected, "{folder:?} {top:?}");
    }
}
