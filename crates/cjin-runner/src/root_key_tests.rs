// codechi:test zut
use super::*;

#[test]
fn root_key_writes_the_top_as_a_dot() {
    for (root, expected) in [("", "."), (".", "."), ("./", "."), ("crates/a", "crates/a"), ("crates/a/", "crates/a")] {
        assert_eq!(root_key(root), expected, "{root:?}");
    }
}
