use crate::temp_name::temp_name;

#[test]
fn temp_name_reads_the_pid_and_start() {
    let cases = [
        ("four fields", "jin-home-12-345-6-7", "jin-home-", 4, Some((12, 345))),
        ("three fields", "cj-12-345-6", "cj-", 3, Some((12, 345))),
        ("too few fields", "jin-home-12-345-6", "jin-home-", 4, None),
        ("too many fields", "cj-12-345-6-7", "cj-", 3, None),
        ("foreign prefix", "other-12-345-6", "cj-", 3, None),
        ("empty field", "cj-12--6", "cj-", 3, None),
        ("signed pid", "cj-+12-345-6", "cj-", 3, None),
        ("non-digit last field", "cj-12-345-x", "cj-", 3, None),
        ("pid past u32", "cj-4294967296-345-6", "cj-", 3, None),
        ("fewer than two fields asked", "cj-12", "cj-", 1, None),
    ];
    for (row, name, prefix, fields, expected) in cases {
        assert_eq!(temp_name(name, prefix, fields), expected, "{row}");
    }
}
