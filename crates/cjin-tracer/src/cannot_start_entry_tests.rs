// codechi:test zut
use super::{cannot_start_entry, tracer_cannot_start};

#[test]
fn cannot_start_entry_formats_and_round_trips() {
    let mut failed = Vec::new();
    for (program, reason, expected) in [
        ("python", "tracer unavailable", "python (tracer unavailable) (TracerCannotStart)"),
        ("/usr/bin/tool", "could not make the scratch TMPDIR: No such file or directory (os error 2)",
            "/usr/bin/tool (could not make the scratch TMPDIR: No such file or directory (os error 2)) (TracerCannotStart)"),
        ("cargo", "outer (inner)", "cargo (outer (inner)) (TracerCannotStart)"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let entry = cannot_start_entry(program, reason);
            assert_eq!(entry, expected);
            assert_eq!(tracer_cannot_start(&entry), Some(reason));
        });
        if result.is_err() { failed.push(program); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
