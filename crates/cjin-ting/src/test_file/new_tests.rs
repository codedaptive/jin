// codechi:test zut
use crate::TestFile;

#[test]
fn new_carries_only_the_path() {
    for (path, expected) in [
        ("tests/b.rs", TestFile { path: "tests/b.rs".into(), level: None }),
    ] {
        assert_eq!(TestFile::new(path), expected);
    }
}
