mod declaration_free_hash {
    use crate::{blob_id, declaration_free_hash};

    #[test]
    fn declaration_free_hash_cases() {
        let cases: &[(&str, &[u8], &[u8], bool, bool)] = &[
            ("declaration edit", b"// codechi:test zut\nfn a() {}\n", b"#  codechi:test zut\nfn a() {}\n", true, false),
            ("body edit", b"// codechi:test zut\nfn a() {}\n", b"// codechi:test zut\nfn b() {}\n", false, false),
            ("second line", b"// codechi:test zut\nfn a() {}\n", b"// codechi:test zut\n// another line\nfn a() {}\n", false, false),
            ("outside whitespace", b"// codechi:test zut\nfn a() {}\n", b"// codechi:test zut\n fn a() {}\n", false, false),
            ("no declaration", b"fn a() {}\n", b"fn a() {}\n", true, true),
            ("code before declaration", b"fn a() {}\n// codechi:test zut\n", b"fn a() {}\n// codechi:test zut\n", true, true),
            ("level edit", b"// codechi:test zut\nfn a() {}\n", b"// codechi:test zit\nfn a() {}\n", true, false),
            ("strips declaration", b"// codechi:test zut\nfn a() {}\n", b"fn a() {}\n", true, true),
            ("skips header comments", b"\n// note\n# note\n# codechi:test zut\nfn a() {}\n", b"\n// note\n# note\nfn a() {}\n", true, true),
        ];
        for &(name, input, other, equal, other_is_blob) in cases {
            let actual = declaration_free_hash(input);
            let expected = if other_is_blob { blob_id(other) } else { declaration_free_hash(other) };
            assert_eq!(actual == expected, equal, "{name}");
        }
    }
}
