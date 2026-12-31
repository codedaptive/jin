use crate::header_declaration;

#[test]
fn finds_only_a_single_word_declaration_in_the_header() {
    for (text, range) in [
        ("// codechi:test zit\nfn f() {}", Some((0, 20))),
        ("\n// note\n// codechi:test zit\n", Some((9, 29))),
        ("fn f() {}\n// codechi:test zit\n", None),
        ("#[test]\n// codechi:test zit\n", None),
        ("// codechi:test zit zut\n", None),
        ("# codechi:test zut\n", Some((0, 19))),
    ] {
        assert_eq!(header_declaration(text.as_bytes()), range, "{text:?}");
    }
}
