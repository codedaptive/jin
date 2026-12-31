// codechi:test zut
use super::has_tracked;
use std::collections::BTreeSet;

#[test]
fn matches_exact_files_and_parent_folders() {
    let tracked = BTreeSet::from(["src/target/x".to_string()]);
    for (path, files, expected) in [
        ("src/target/x", &tracked, true),
        ("src/target", &tracked, true),
        ("src/targets", &tracked, false),
        ("src/target", &BTreeSet::new(), false),
    ] {
        assert_eq!(has_tracked(path, files), expected, "{path} in {files:?}");
    }
}
