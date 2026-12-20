// codechi:test zut
use crate::listed_in_full::listed_in_full;

#[test]
fn each_overlapping_root_needs_its_own_whole_listing() {
    let roots = [("py", "a"), ("rs", "a"), ("py", "b")];
    for (sources, expected) in [
        (vec!["py:a", "rs:a"], true),
        (vec!["py:a/test.py", "rs:a"], false),
        (vec!["py:a", "py:b"], false),
        (vec![], false),
    ] {
        assert_eq!(listed_in_full(roots, |path| path == "a", |key| sources.contains(&key)), expected, "{sources:?}");
    }
}
