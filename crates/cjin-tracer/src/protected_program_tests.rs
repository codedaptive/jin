// codechi:test zut
mod protected_program {
    #[test]
    fn extracts_only_protected_paths() {
        for (entry, expected) in [
            ("/usr/bin/xcrun (Protected)", Some("/usr/bin/xcrun")),
            ("/My Tools/tool (v2) (Protected)", Some("/My Tools/tool (v2)")),
            ("/bin/sh (cannot prepare traced copy: /tmp/sh: No such file (os error 2)) (Protected)", Some("/bin/sh")),
            ("/bin/sh (cannot start traced copy: Operation not permitted (os error 1)) (Protected)", Some("/bin/sh")),
            ("/bin/ls (the signed copy did not load the tracer) (Protected)", Some("/bin/ls")),
            ("/bin/ls (the program changed during the run) (Protected)", Some("/bin/ls")),
            ("/bin/ls (the installed program changed during the run) (Protected)", Some("/bin/ls")),
            ("/My Tools/tool (v2) (the program changed during the run) (Protected)", Some("/My Tools/tool (v2)")),
            ("/bin/sh (TraceForbidden)", Some("/bin/sh")),
            ("/bin/sh (TracerCannotStart)", None),
            ("/bin/sh (NotInjected)", None),
            ("/bin/ls (ReadLost)", None),
        ] {
            assert_eq!(crate::protected_program(entry), expected, "{entry}");
        }
    }
}
