// codechi:test zut
use crate::unknown_level::unknown_level;

#[test]
fn unknown_fix() {
    for (row, line, tokens) in [
        ("unknown", unknown_level("a/x.rs", "unit", &["zut", "zit", "rit"].map(String::from)),
            vec!["a/x.rs", "unit", "zut", "zit", "rit"]),
    ] {
        for token in tokens {
            assert!(line.contains(token), "{row}: missing {token} in {line}");
        }
    }
}
