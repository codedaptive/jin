// codechi:test zut
use crate::failed::failed;

#[test]
fn failed_is_every_outcome_but_pass_and_skipped() {
    for (outcome, expected) in [("pass", false), ("skipped", false), ("fail", true), ("error", true), ("disputed", true)] {
        assert_eq!(failed(outcome), expected, "{outcome}");
    }
}
