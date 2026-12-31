// codechi:test zut
use super::cut_marker;

#[test]
fn formats_cut_marker() {
    for (count, expected) in [
        (5, "\n[jin: 5 characters cut]\n"),
        (134_495, "\n[jin: 134495 characters cut]\n"),
    ] {
        assert_eq!(cut_marker(count), expected, "count {count}");
    }
}
