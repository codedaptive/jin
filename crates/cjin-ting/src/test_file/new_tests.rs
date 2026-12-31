// codechi:test zut
use crate::TestFile;

#[test]
fn new_carries_only_the_path() {
    assert_eq!(TestFile::new("tests/b.rs"), TestFile { path: "tests/b.rs".into(), level: None });
}
