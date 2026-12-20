// codechi:test zut
mod protected_program {
    #[test]
    fn extracts_only_protected_paths() {
        for (entry, expected) in [
            ("/usr/bin/xcrun (Protected)", Some("/usr/bin/xcrun")),
            ("/My Tools/tool (v2) (Protected)", Some("/My Tools/tool (v2)")),
            ("/bin/sh (TraceForbidden)", Some("/bin/sh")),
            ("/bin/sh (TracerCannotStart)", None),
            ("/bin/sh (NotInjected)", None),
            ("/bin/ls (ReadLost)", None),
        ] {
            assert_eq!(crate::protected_program(entry), expected, "{entry}");
        }
    }
}
