// codechi:test zut
use super::*;

#[test]
fn stored_outcome_of_cases() {
    for (outcome, output, expected) in [
        ("pass", None, StoredOutcome::Result("pass".into())),
        ("fail", None, StoredOutcome::Result("fail".into())),
        ("skipped", None, StoredOutcome::Skip),
        ("error", Some("the test was skipped when run"), StoredOutcome::Skip),
        ("error", Some("log"), StoredOutcome::Result("error".into())),
    ] {
        assert_eq!(
            stored_outcome_of(outcome, || Ok::<_, &str>([output.expect("output must not be read")])),
            Ok(expected), "{outcome}: {output:?}"
        );
    }
}
