// codechi:test zut
use super::{classify_outcome, StoredOutcome};

#[test]
fn classifies_current_and_legacy_skips_and_preserves_results() {
    let ignored = "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n";
    let cut = format!("{ignored:x<32768}\n[jin: 5 characters cut]\n{}", "t".repeat(32_768));
    let mut mismatches = Vec::new();
    for (kind, outcome, output, expected) in [
        (Some("cargo"), "error", cut.as_str(), StoredOutcome::Result("error".into())),
        (Some("cargo"), "error", "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 2 ignored\n", StoredOutcome::Result("error".into())),
        (Some("cargo"), "error", ignored, StoredOutcome::Skip),
        (None, "error", ignored, StoredOutcome::Result("error".into())),
        (Some("pytest"), "error", "the runner did not run exactly one test: 1 skipped in 0.01s", StoredOutcome::Skip),
        (None, "error", "the runner did not run exactly one test: 1 skipped in 0.01s", StoredOutcome::Result("error".into())),
        (Some("cargo"), "error", "running 3 tests\ntest a::b ... ignored\n", StoredOutcome::Skip),
        (None, "error", "running 3 tests\ntest a::b ... ignored\n", StoredOutcome::Result("error".into())),
        (Some("cargo"), "error", "running 3 tests\ntest other ... ignored\n", StoredOutcome::Result("error".into())),
        (Some("swift"), "error", "the test was skipped when run, so it proves nothing", StoredOutcome::Skip),
        (None, "error", "the test was skipped when run, so it proves nothing", StoredOutcome::Result("error".into())),
        (Some("cargo"), "error", "the test was skipped when run, so it proves nothing", StoredOutcome::Result("error".into())),
        (None, "skipped", "any", StoredOutcome::Skip),
        (Some("swift"), "error", "the test was skipped when run", StoredOutcome::Result("error".into())),
        (None, "error", "log", StoredOutcome::Result("error".into())),
        (None, "pass", "", StoredOutcome::Result("pass".into())),
        (None, "fail", "log", StoredOutcome::Result("fail".into())),
    ] {
        let actual = classify_outcome(kind, outcome.into(), "rs:a/test/target::a::b", || Ok::<_, std::convert::Infallible>([output]));
        if actual != Ok(expected.clone()) { mismatches.push((outcome, output, expected, actual)); }
    }
    assert_eq!(mismatches, vec![]);
}
