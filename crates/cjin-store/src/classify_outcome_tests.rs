// codechi:test zut
use super::{classify_outcome, StoredOutcome};

#[test]
fn classifies_current_and_legacy_skips_and_preserves_results() {
    let ignored = "test result: ok. 0 passed; 0 failed; 2 ignored\n";
    let cut = format!("{ignored:x<32768}\n[jin: 5 characters cut]\n{}", "t".repeat(32_768));
    for (outcome, output, expected) in [
        ("error", cut.as_str(), StoredOutcome::Result("error".into())),
        ("error", ignored, StoredOutcome::Skip),
        ("skipped", "any", StoredOutcome::Skip),
        ("error", "the test was skipped when run", StoredOutcome::Skip),
        ("error", "log", StoredOutcome::Result("error".into())),
        ("pass", "", StoredOutcome::Result("pass".into())),
        ("fail", "log", StoredOutcome::Result("fail".into())),
    ] {
        let actual = classify_outcome(outcome.into(), || Ok::<_, std::convert::Infallible>([output]));
        assert_eq!(actual, Ok(expected), "{outcome}: {output}");
    }
}
