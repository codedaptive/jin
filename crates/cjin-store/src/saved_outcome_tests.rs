// codechi:test zut
use super::saved_outcome;

#[test]
fn classifies_skips_before_saving() {
    for (outcome, output, expected) in [
        ("pass", "log", "pass"),
        ("error", "the test was skipped when run", "skipped"),
        ("error", "log", "error"),
        ("skipped", "", "skipped"),
        ("fail", "the test was skipped when run", "fail"),
    ] {
        assert_eq!(saved_outcome(outcome, output), expected, "{outcome}: {output}");
    }
}
