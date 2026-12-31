// codechi:test zut
#[test]
fn cannot_start_parts_pairs_each_program_with_its_startup_reason() {
    let scratch = "could not make the scratch TMPDIR: No such file or directory (os error 2)";
    for (entry, expected) in [
        ("python (TracerCannotStart: tracer unavailable)", Some(("python", "tracer unavailable"))),
        ("python (TracerCannotStart: could not make the scratch TMPDIR: No such file or directory (os error 2))",
            Some(("python", scratch))),
        ("/usr/bin/python3 (TracerCannotStart: could not make the scratch TMPDIR: No such file or directory (os error 2))",
            Some(("/usr/bin/python3", scratch))),
        ("/Applications/Xcode (beta)/usr/bin/xcodebuild (TracerCannotStart: outer (inner))",
            Some(("/Applications/Xcode (beta)/usr/bin/xcodebuild", "outer (inner)"))),
        ("/My Tools/tool (v2) (TracerCannotStart: tracer unavailable)", Some(("/My Tools/tool (v2)", "tracer unavailable"))),
        ("/My Tools/tool (v2) (TracerCannotStart: outer (inner))", Some(("/My Tools/tool (v2)", "outer (inner)"))),
        ("test (TracerCannotStart)", Some(("test", "the tracer did not start"))),
        ("/My Tools/python3 (v2) (TracerCannotStart: cannot start traced copy: Operation not permitted (os error 1))",
            Some(("/My Tools/python3 (v2)", "cannot start traced copy: Operation not permitted (os error 1)"))),
        ("/bin/sh (Protected)", None),
        ("x (ReadLost)", None),
        ("x (Protected)", None),
        ("x (NotInjected)", None),
        ("x (TraceForbidden)", None),
    ] {
        assert_eq!(crate::cannot_start_parts(entry), expected, "{entry}");
    }
}
