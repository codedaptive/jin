use crate::never_equal;

#[test]
fn never_equal_recognizes_unchecked_and_unreadable_states() {
    for (hash, expected) in [
        ("unchecked", true),
        ("unreadable:", true),
        ("unreadable:names:", true),
        ("unreadable:3:1700000000.000000000", true),
        ("unreadable:3:1+x", true),
        ("-", false),
        ("d", false),
        ("f", false),
        ("", false),
        ("abc123", false),
        ("uncheckedx", false),
        ("x-unreadable:", false),
    ] {
        assert_eq!(never_equal(hash), expected, "hash={hash:?}");
    }
}
