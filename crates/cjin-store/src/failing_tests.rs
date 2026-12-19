// codechi:test zut
use super::*;

#[test]
fn only_pass_and_skip_are_not_failures() {
    for (outcome, expected) in [("pass", false), (SKIPPED, false), ("fail", true), ("Skipped", true)] {
        assert_eq!(failing(outcome), expected, "{outcome}");
    }
}
