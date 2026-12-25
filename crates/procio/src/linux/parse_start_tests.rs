use crate::linux::parse_start::parse_start;

#[test]
fn parse_start_reads_the_state_and_start_ticks() {
    let cases = [
        ("running", "1234 (bash) S 1000 1234 999 34816 1240 4194304 1234 5678 0 0 250 75 0 0 20 0 1 0 123456 12345678 1234\n",
            Some((false, 123456))),
        ("comm with spaces and parentheses", "42 (a (b) c) R 1 40 41 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0 5 0 0", Some((false, 5))),
        ("zombie", "77 (sh) Z 42 42 7 0 -1 4227084 0 0 0 0 1 0 0 0 20 0 1 0 9 0 0", Some((true, 9))),
        ("dead", "77 (sh) X 42 42 7 0 -1 4227084 0 0 0 0 1 0 0 0 20 0 1 0 9 0 0", Some((true, 9))),
        ("empty", "", None),
        ("no start field", "5 (x) S 1 1 1 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0", None),
        ("non-numeric start", "5 (x) S 1 1 1 0 -1 0 0 0 0 0 7 3 0 0 20 0 1 0 x 0 0", None),
    ];
    for (name, input, expected) in cases {
        assert_eq!(parse_start(input), expected, "{name}");
    }
}
