#[test]
fn without_declaration_cases() {
    let cases = [
        ("middle", (1, 3), b"ad".as_slice()),
        ("start", (0, 2), b"cd"),
        ("end", (2, 4), b"ab"),
        ("empty", (2, 2), b"abcd"),
    ];
    for (name, span, expected) in cases {
        assert_eq!(crate::without_declaration(b"abcd", span), expected, "{name}");
    }
}
