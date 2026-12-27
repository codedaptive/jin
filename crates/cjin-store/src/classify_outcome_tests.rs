// codechi:test zut
use super::{classify_outcome, StoredOutcome};

#[test]
fn classifies_current_and_legacy_skips_and_preserves_results() {
    let ignored = "test result: ok. 0 passed; 0 failed; 1 ignored\n";
    let cut = format!("{ignored:x<32768}\n[jin: 5 characters cut]\n{}", "t".repeat(32_768));
    let mut mismatches = Vec::new();
    for (outcome, output, expected) in [
        ("error", cut.as_str(), StoredOutcome::Result("error".into())),
        ("error", "test result: ok. 0 passed; 0 failed; 2 ignored\n", StoredOutcome::Result("error".into())),
        ("error", ignored, StoredOutcome::Skip),
        ("error", "the runner did not run exactly one test: 1 skipped in 0.01s", StoredOutcome::Skip),
        ("error", "running 3 tests\ntest a::b ... ignored\n", StoredOutcome::Skip),
        ("error", "running 3 tests\ntest other ... ignored\n", StoredOutcome::Result("error".into())),
        ("error", "the test was skipped when run, so it proves nothing", StoredOutcome::Skip),
        ("skipped", "any", StoredOutcome::Skip),
        ("error", "the test was skipped when run", StoredOutcome::Result("error".into())),
        ("error", "log", StoredOutcome::Result("error".into())),
        ("pass", "", StoredOutcome::Result("pass".into())),
        ("fail", "log", StoredOutcome::Result("fail".into())),
    ] {
        let actual = classify_outcome(outcome.into(), "rs:a/test/target::a::b", || Ok::<_, std::convert::Infallible>([output]));
        if actual != Ok(expected.clone()) { mismatches.push((outcome, output, expected, actual)); }
    }
    assert_eq!(mismatches, vec![]);
}
