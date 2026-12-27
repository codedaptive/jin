// codechi:test zut
#[test]
fn extracts_only_startup_programs() {
    for (entry, expected) in [
        ("/usr/bin/python3 (TracerCannotStart: could not make the scratch TMPDIR: No such file or directory (os error 2))", Some("/usr/bin/python3")),
        ("/My Tools/tool (v2) (TracerCannotStart: outer (inner))", Some("/My Tools/tool (v2)")),
        ("test (TracerCannotStart)", Some("test")),
        ("x (ReadLost)", None),
        ("x (Protected)", None),
        ("x (TraceForbidden)", None),
    ] {
        assert_eq!(crate::cannot_start_program(entry), expected, "{entry}");
    }
}
