// codechi:test zut
use super::fault_ending;

#[test]
fn fault_ending_prefixes_only_the_last_line() {
    for (text, expected) in [
        ("tool fault: git; slower path: g", "cjin: tool fault: git; slower path: g"),
        (
            "cause\nfork line\ntool fault: x; slower path: y",
            "cause\nfork line\ncjin: tool fault: x; slower path: y",
        ),
    ] {
        assert_eq!(fault_ending(text), expected, "{text}");
    }
}
