// codechi:test zut
use crate::unzoned_level::unzoned_level;

#[test]
fn unzoned_fix() {
    for (row, line, tokens) in [
        ("unzoned", unzoned_level("b/y.rs", "zit", Some("rit")),
            vec!["b/y.rs", "zit", "paths = [", "codechi:test rit"]),
    ] {
        for token in tokens {
            assert!(line.contains(token), "{row}: missing {token} in {line}");
        }
    }
}
