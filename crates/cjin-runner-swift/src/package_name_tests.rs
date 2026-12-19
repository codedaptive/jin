use super::*;

#[test]
fn names() {
    for (path, name) in [("", "_top"), ("sample", "sample"), ("a/b/c", "a%b%c")] {
        assert_eq!(package_name(path), name);
    }
}
