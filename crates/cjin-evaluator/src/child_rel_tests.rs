// codechi:test zut
use super::child_rel;

#[test]
fn child_rel_joins_below_the_root_only() {
    for (dir, expected) in [("", "a"), (".", "a"), ("d", "d/a"), ("d/", "d/a")] {
        assert_eq!(child_rel(dir, "a"), expected, "dir={dir:?}");
    }
}
