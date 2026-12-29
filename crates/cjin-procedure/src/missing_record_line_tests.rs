// codechi:test zut
use super::missing_record_line;

#[test]
fn the_node_is_named_twice_around_the_reason_as_given() {
    for (case, node, reason, expected) in [
        ("one reason", "zone:a", "A", "zone:a: a stored record cannot be read (A); it is missing, so zone:a is not proven."),
        ("joined reasons", "repo", "A; B", "repo: a stored record cannot be read (A; B); it is missing, so repo is not proven."),
    ] {
        assert_eq!(missing_record_line(node, reason), expected, "{case}");
    }
}
