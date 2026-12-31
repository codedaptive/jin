// codechi:test zut
mod trace_forbidden {
    #[test]
    fn recognizes_trace_forbidden() {
        for (entry, expected) in [
            ("/bin/sh (TraceForbidden)", true),
            ("/usr/bin/xcrun (Protected)", false),
            ("/bin/ls (ReadLost)", false),
            ("/bin/sh (NotInjected)", false),
            ("cargo (TracerCannotStart: x)", false),
        ] {
            assert_eq!(crate::trace_forbidden(entry), expected, "{entry}");
        }
    }
}
