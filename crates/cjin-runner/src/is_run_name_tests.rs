// codechi:test zut
use crate::is_run_name::is_run_name;

#[test]
fn is_run_name_is_the_prefix_and_eight_base_36_digits() {
    for (name, prefix, expected) in [
        ("ccjin-abcd1234", "ccjin-", true),
        ("ccjin-09azzzzz", "ccjin-", true),
        ("abcd1234", "", true),
        ("ccjin-abcd123", "ccjin-", false),
        ("ccjin-abcd12345", "ccjin-", false),
        ("ccjin-", "ccjin-", false),
        ("ccjin-ABCD1234", "ccjin-", false),
        ("ccjin-abcd-234", "ccjin-", false),
        ("ccjin-abcdef\u{e9}", "ccjin-", false),
        ("other-abcd1234", "ccjin-", false),
        ("abcd1234", "ccjin-", false),
        ("ccjin-abcd1234", "", false),
        ("ccjin-ccjin-abcd1234", "ccjin-", false),
    ] {
        assert_eq!(is_run_name(name, prefix), expected, "{name} with {prefix:?}");
    }
}
