use crate::linux::parse_btime::parse_btime;

#[test]
fn parse_btime_reads_the_boot_second() {
    let cases = [
        ("among other lines", "cpu  1 2 3 4\nctxt 99\nbtime 1704067200\nprocesses 7\n", Some(1_704_067_200)),
        ("no btime line", "cpu  1 2 3 4\nctxt 99\n", None),
        ("non-numeric", "btime soon\n", None),
        ("empty", "", None),
    ];
    for (name, input, expected) in cases {
        assert_eq!(parse_btime(input), expected, "{name}");
    }
}
