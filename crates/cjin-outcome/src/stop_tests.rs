// codechi:test zut
use super::stop;

#[test]
fn recognizes_scan_boundaries() {
    let mut failures = Vec::new();
    for (line, want) in [
        ("test a ... ok", true),
        ("---- a stdout ----", true),
        ("failures:", true),
        ("running 2 tests", true),
        ("ok", false),
        ("test result: ok.", false),
        ("    a", false),
    ] {
        let got = stop(line);
        if got != want {
            failures.push(format!("{line:?}: got {got}; expected {want}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
