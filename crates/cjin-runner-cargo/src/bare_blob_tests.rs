use crate::bare_blob::bare_blob;

#[test]
fn only_the_declaration_is_omitted_from_the_blob() {
    assert_eq!(bare_blob(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    let body = bare_blob(b"fn f() {}\n");
    for (text, same) in [
        ("// codechi:test zut\nfn f() {}\n", true),
        ("// codechi:test zit\nfn f() {}\n", true),
        ("// codechi:test zit\nfn g() {}\n", false),
    ] {
        assert_eq!(bare_blob(text.as_bytes()) == body, same, "{text:?}");
    }
}
