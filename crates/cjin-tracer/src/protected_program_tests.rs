// codechi:test zut
mod protected_program {
    #[test]
    fn extracts_only_protected_paths() {
        for (entry, expected) in [
            ("/usr/bin/xcrun (Protected)", Some("/usr/bin/xcrun")),
            ("/My Tools/tool (v2) (Protected)", Some("/My Tools/tool (v2)")),
            ("/bin/sh (Protected)", Some("/bin/sh")),
            ("/opt/tool (TracerCannotStart: cannot prepare traced copy: No space left on device (os error 28))", None),
            ("/bin/sh (TraceForbidden)", Some("/bin/sh")),
            ("/bin/sh (TracerCannotStart)", None),
            ("/bin/sh (NotInjected)", None),
            ("/bin/ls (ReadLost)", None),
        ] {
            assert_eq!(crate::protected_program(entry), expected, "{entry}");
        }
    }
}
