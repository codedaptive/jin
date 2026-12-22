// codechi:test zut
use super::entry_status;

#[test]
fn recognizes_status_suffixes_and_whole_skips() {
    let mut failures = Vec::new();
    for (line, want) in [
        ("ok", Some("pass")),
        ("xok", Some("pass")),
        ("   ok", Some("pass")),
        ("FAILED", Some("fail")),
        ("printFAILED", Some("fail")),
        ("ignored", Some("skipped")),
        ("ignored, needs git", Some("skipped")),
        ("  ignored", Some("skipped")),
        ("xignored", None),
        ("okay", None),
        ("", None),
        ("failures:", None),
    ] {
        let got = entry_status(line);
        if got != want {
            failures.push(format!("{line:?}: got {got:?}; expected {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
