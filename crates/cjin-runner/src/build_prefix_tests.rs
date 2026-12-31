// codechi:test zut
use crate::build_prefix;

#[test]
fn classifies_build_ends() {
    for (code, signal, expected) in [
        (Some(0), None, ""),
        (Some(1), None, "1:"),
        (Some(101), None, "1:"),
        (None, Some(9), "1:"),
        (None, None, "4:"),
    ] {
        assert_eq!(build_prefix(code, signal), expected, "{code:?} {signal:?}");
    }
}
