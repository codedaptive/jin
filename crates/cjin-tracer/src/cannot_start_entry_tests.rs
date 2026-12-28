// codechi:test zut
use super::{cannot_start_entry, cannot_start_parts};

#[test]
fn cannot_start_entry_formats_and_round_trips() {
    let mut failed = Vec::new();
    for (program, reason, expected) in [
        ("python", "tracer unavailable", "python (TracerCannotStart: tracer unavailable)"),
        ("/usr/bin/tool", "could not make the scratch TMPDIR: No such file or directory (os error 2)",
            "/usr/bin/tool (TracerCannotStart: could not make the scratch TMPDIR: No such file or directory (os error 2))"),
        ("cargo", "outer (inner)", "cargo (TracerCannotStart: outer (inner))"),
        ("/Applications/Xcode (beta)/usr/bin/xcodebuild", "outer (inner)",
            "/Applications/Xcode (beta)/usr/bin/xcodebuild (TracerCannotStart: outer (inner))"),
        ("/My Tools/tool (v2)", "tracer unavailable", "/My Tools/tool (v2) (TracerCannotStart: tracer unavailable)"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let entry = cannot_start_entry(program, reason);
            assert_eq!(entry, expected);
            assert_eq!(cannot_start_parts(&entry), Some((program, reason)));
        });
        if result.is_err() { failed.push(program); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
