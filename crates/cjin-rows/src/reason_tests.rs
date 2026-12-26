// codechi:test zut
use crate::Reason;

#[test]
fn display() {
    for (reason, expected) in [
        (Reason::Reported, "reported"),
        (Reason::Exit(101), "exit 101"),
        (Reason::Signal("SIGSEGV".into()), "signal SIGSEGV"),
        (Reason::Limit, "limit"),
        (Reason::Unclear, "unclear"),
    ] {
        assert_eq!(reason.to_string(), expected, "{reason:?}");
    }
}
