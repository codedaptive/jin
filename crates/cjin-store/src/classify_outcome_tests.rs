// codechi:test zut
use super::{classify_outcome, StoredOutcome};

#[test]
fn only_the_skipped_outcome_is_a_skip() {
    for (outcome, output, expected) in [
        ("skipped", "any", StoredOutcome::Skip),
        ("error", "the test was skipped when run", StoredOutcome::Result("error".into())),
        ("error", "log", StoredOutcome::Result("error".into())),
        ("pass", "", StoredOutcome::Result("pass".into())),
        ("fail", "log", StoredOutcome::Result("fail".into())),
    ] {
        let actual = classify_outcome(outcome.into(), || Ok::<_, std::convert::Infallible>([output]));
        assert_eq!(actual, Ok(expected), "{outcome}: {output}");
    }
}
