// codechi:test zut
use super::{failed_tests, RunnerKinds, SavedRun};

#[test]
fn failures_exclude_passes_and_skips_in_run_order() {
    let runs = [
        ("sw:passing", "pass", "log"),
        ("sw:failure", "fail", "log"),
        ("sw:error", "error", "log"),
        ("sw:implicit skip", "error", "the test was skipped when run, so it proves nothing"),
        ("sw:explicit skip", "skipped", ""),
    ].map(|(test, outcome, output)| SavedRun {
        test, outcome, output, key: "k", rows: &[], duration_ms: Some(0), platform: "", caller: "", group: None, reason: None,
    });
    for (kinds, expected) in [
        (RunnerKinds::from([("sw".into(), "swift".into())]), vec!["sw:failure", "sw:error"]),
        (RunnerKinds::new(), vec!["sw:failure", "sw:error", "sw:implicit skip"]),
    ] {
        assert_eq!(failed_tests(&kinds, &runs), expected, "{kinds:?}");
    }
}
