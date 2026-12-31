// codechi:test zut
use super::enclosing;

#[test]
fn enclosing_rows() {
    for (root, expected) in [("a/b/c", vec!["a/b", "a", ""]), ("x", vec![""]), ("", vec![])] {
        assert_eq!(enclosing(root), expected, "{root:?}");
    }
}
