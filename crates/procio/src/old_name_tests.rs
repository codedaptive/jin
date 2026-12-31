use crate::old_name::old_name;

#[test]
fn old_name_reads_the_name_pid_and_time() {
    let cases = [
        ("plain", ".old-build-12-345", Some(("build", 12, 345))),
        ("name with dashes", ".old-a-b-c-12-345", Some(("a-b-c", 12, 345))),
        ("all-digit name", ".old-7-12-345", Some(("7", 12, 345))),
        ("only one prefix is stripped", ".old-.old-x-1-2", Some((".old-x", 1, 2))),
        ("no prefix", "build-12-345", None),
        ("missing field", ".old-12-345", None),
        ("empty name", ".old--12-345", None),
        ("empty pid", ".old-x--345", None),
        ("empty time", ".old-x-12-", None),
        ("non-digit pid", ".old-x-+12-345", None),
        ("non-digit time", ".old-x-12-+345", None),
        ("pid past u32", ".old-x-4294967296-345", None),
    ];
    for (row, input, expected) in cases {
        assert_eq!(old_name(input), expected, "{row}");
    }
}
