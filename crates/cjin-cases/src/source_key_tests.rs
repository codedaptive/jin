use crate::source_key;

#[test]
fn writes_source_keys() {
    for (runner, path, expected) in [
        ("rs", "", "rs:."),
        ("py", "", "py:."),
        ("rs", "crates/a", "rs:crates/a"),
    ] {
        assert_eq!(source_key(runner, path), expected, "{runner}:{path:?}");
    }
}
