use crate::header_declaration;

#[test]
fn header_declaration_cases() {
    let cases = [
        ("slashes", "// codechi:test zut\nfn a() {}", Some((0, 20))),
        ("hash", "# codechi:test zit\npass", Some((0, 19))),
        ("after comments", "\n// note\n# note\n# codechi:test zut\npass", Some((16, 35))),
        ("after code", "pass\n# codechi:test zut\n", None),
        ("outer attribute", "#[test]\n// codechi:test zut\n", None),
        ("inner attribute", "#![no_std]\n// codechi:test zut\n", None),
        ("missing level", "# codechi:test\n", None),
        ("two words", "// codechi:test zut zit\n", None),
        ("missing separator", "# codechi:testzut\n", None),
        ("no final newline", "// codechi:test zut", Some((0, 19))),
        ("empty", "", None),
    ];
    for (name, input, expected) in cases {
        assert_eq!(header_declaration(input.as_bytes()), expected, "{name}");
    }
}
