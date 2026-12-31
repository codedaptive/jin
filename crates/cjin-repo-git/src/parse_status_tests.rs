// codechi:test zut
#[test]
fn parse_status() {
    for (prefix, input, expected) in [
        ("", vec!["1 .M N... 100644 100644 100644 aaa aaa file name", "? file name"], vec!["file name"]),
        ("a/", vec!["u UU N... 100644 100644 100644 100644 a b c a/conflict"], vec!["conflict"]),
        ("a/", vec!["? a/new", "? a/", "? ab/no", "! a/ignored"], vec!["new"]),
        ("", vec!["2 R. N... 100644 100644 100644 a b R100 new", "? old"], vec!["? old", "new"]),
        ("a/", vec!["2 C. N... 100644 100644 100644 a b C100 b/out", "a/in"], vec!["in"]),
    ] {
        let records: Vec<_> = input.iter().copied().map(String::from).collect();
        let paths = crate::parse_status::parse_status(&records, prefix);
        assert_eq!(paths.into_iter().collect::<Vec<_>>(), expected, "{input:?}");
    }
}
