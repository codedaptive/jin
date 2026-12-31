// codechi:test zut
use crate::tests_left;

#[test]
fn tests_left_names_and_counts_known_tests_or_says_unknown() {
    for (tests, expected) in [
        (vec!["py:a".into(), "py:b".into()], "tests left: py:a, py:b (2)"),
        (vec!["py:a".into()], "tests left: py:a (1)"),
        (vec![], "how many tests are left is not yet known"),
    ] {
        assert_eq!(tests_left(&tests), expected, "{tests:?}");
    }
}
