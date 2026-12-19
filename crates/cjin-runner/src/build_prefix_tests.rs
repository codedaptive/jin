// codechi:test zut
use crate::build_prefix;

#[test]
fn classifies_build_exit_codes() {
    for (code, expected) in [(Some(0), ""), (Some(1), "1:"), (Some(101), "1:"), (None, "4:")] {
        assert_eq!(build_prefix(code), expected, "{code:?}");
    }
}
