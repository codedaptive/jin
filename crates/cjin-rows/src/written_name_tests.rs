// codechi:test zut
use super::*;

#[test]
fn writes_names_in_their_written_form() {
    for (path, expected) in [("", "."), (".", "."), ("src", "src"), ("a/b", "a/b")] {
        assert_eq!(written_name(path), expected, "{path:?}");
    }
}
