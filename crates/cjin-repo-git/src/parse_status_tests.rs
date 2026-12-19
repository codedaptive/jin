// codechi:test zut
use std::collections::BTreeSet;

#[test]
fn parse_status() {
    for (input, expected) in [
        ("1 .M N... 100644 100644 100644 abc abc changed\0", vec!["changed"]),
        ("1 A. N... 000000 100644 100644 000 abc new file\0", vec!["new file"]),
        ("1 .D N... 100644 100644 000000 abc abc gone\0", vec!["gone"]),
        ("u UU N... 100644 100644 100644 100644 aaa bbb ccc conflict here\0", vec!["conflict here"]),
        ("# branch.head main\0? stray\x001 .M N... 100644 100644 100644 abc abc \0", vec![]),
    ] {
        let paths: BTreeSet<_> = expected.into_iter().map(String::from).collect();
        assert_eq!(crate::parse_status::parse_status(input.as_bytes()), paths, "{input:?}");
    }
}
