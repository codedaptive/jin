// codechi:test zut
use crate::{place::Place::*, tracked::Tracked};

#[test]
fn parse_tracked() {
    let file = |path: &str, mode: &str, id: &str, place| Tracked {
        path: path.into(), mode: mode.into(), id: id.into(), place,
    };
    let bad = || Err("ls-files gave an entry that cannot be read".to_string());
    for (input, expected) in [
        ("H 100644 a 0\tx\0", Ok(vec![file("x", "100644", "a", CheckedOut)])),
        ("S 100644 b 0\ty\0", Ok(vec![file("y", "100644", "b", LeftOut)])),
        ("H 100644 a 0\tx\0R 100755 b 0\tx\0", Ok(vec![file("x", "100644", "a", Missing)])),
        ("M 100644 a 1\tx\0M 100755 b 2\tx\0M 100644 c 3\tx\0", Ok(vec![file("x", "100644", "a", CheckedOut)])),
        ("R 100644 a 0\tx\0S 100644 b 0\tx\0R 100644 c 0\tx", Ok(vec![file("x", "100644", "a", LeftOut)])),
        ("H 100755 a 0\tz\0\0H 120000 b 0\ty\0H 160000 c 0\tx\0", Ok(vec![
            file("z", "100755", "a", CheckedOut),
            file("y", "120000", "b", CheckedOut),
            file("x", "160000", "c", CheckedOut),
        ])),
        ("H 100644 d 0\tdir\\café noir", Ok(vec![file("dir/café noir", "100644", "d", CheckedOut)])),
        ("H 100644 a 0\tx\0X 100644 b 0\ty\0", bad()),
        ("H 100600 a 0\tx", bad()),
        ("H 100644 a 0 x", bad()),
        ("H 100644 a 0\t", bad()),
        ("H 100644  0\tx", bad()),
        ("H 100644 a 0 extra\tx", bad()),
    ] {
        assert_eq!(crate::parse_tracked::parse_tracked(input.as_bytes()), expected, "{input:?}");
    }
}
