// codechi:test zut
use super::{failed_tests, SavedRun};

#[test]
fn failures_exclude_passes_and_skips_in_run_order() {
    let runs = [
        ("passing", "pass", "log"),
        ("failure", "fail", "log"),
        ("error", "error", "log"),
        ("implicit skip", "error", "the test was skipped when run, so it proves nothing"),
        ("explicit skip", "skipped", ""),
    ].map(|(test, outcome, output)| SavedRun {
        test, outcome, output, key: "k", rows: &[], duration_ms: 0, platform: "", caller: "", group: None, reason: None,
    });
    assert_eq!(failed_tests(&runs), ["failure", "error"]);
}
