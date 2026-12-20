// codechi:test zut
use super::tracer_cannot_start;

#[test]
fn tracer_cannot_start_extracts_only_startup_faults() {
    let mut failed = Vec::new();
    for (entry, expected) in [
        ("python (tracer unavailable) (TracerCannotStart)", Some("tracer unavailable")),
        ("python (could not make the scratch TMPDIR: No such file or directory (os error 2)) (TracerCannotStart)",
            Some("could not make the scratch TMPDIR: No such file or directory (os error 2)")),
        ("test (TracerCannotStart)", Some("the tracer did not start")),
        ("x (ReadLost)", None),
        ("x (Protected)", None),
        ("x (TraceForbidden)", Some("ptrace was refused")),
    ] {
        if tracer_cannot_start(entry) != expected { failed.push(entry); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
