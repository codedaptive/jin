// codechi:test zut
use crate::Reason;

#[test]
fn parse() {
    for reason in [
        Reason::Reported,
        Reason::Exit(0),
        Reason::Exit(-1),
        Reason::Exit(i32::MAX),
        Reason::Exit(i32::MIN),
        Reason::Signal("SIGKILL".into()),
        Reason::Signal(" x".into()),
        Reason::Limit,
        Reason::Unclear,
    ] {
        let text = reason.to_string();
        assert_eq!(Reason::parse(&text), Some(reason), "{text:?}");
    }
    for (text, expected) in [
        ("reported", Some(Reason::Reported)),
        ("exit 3", Some(Reason::Exit(3))),
        ("signal SIGTERM", Some(Reason::Signal("SIGTERM".into()))),
        ("limit", Some(Reason::Limit)),
        ("unclear", Some(Reason::Unclear)),
        ("exit 03", None),
        ("exit +3", None),
        ("exit", None),
        ("exit ", None),
        ("exit x", None),
        ("exit 2147483648", None),
        ("signal ", None),
        ("signal", None),
        ("Reported", None),
        (" reported", None),
        ("limit ", None),
        ("", None),
        ("skipped", None),
    ] {
        assert_eq!(Reason::parse(text), expected, "{text:?}");
    }
}
