// codechi:test zut
use super::fault_ending;

#[test]
fn fault_ending_prefixes_only_the_last_line() {
    for (held, text, expected) in [
        (None, "tool fault: git; slower path: g", "cjin: tool fault: git; slower path: g"),
        (
            None,
            "cause\nfork line\ntool fault: x; slower path: y",
            "cause\nfork line\ncjin: tool fault: x; slower path: y",
        ),
        (
            Some("held"),
            "tool fault: git; slower path: g",
            "held\ncjin: tool fault: git; slower path: g",
        ),
        (
            Some("held"),
            "cause\nfork line\ntool fault: x; slower path: y",
            "held\ncause\nfork line\ncjin: tool fault: x; slower path: y",
        ),
    ] {
        assert_eq!(fault_ending(held.map(str::to_owned), text), expected, "{held:?} {text}");
    }
}
