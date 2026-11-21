use receipts::{Outcome, Verdict};

use super::stood_still::stood_still;

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

#[test]
fn the_same_hash_keeps_the_outcome() {
    assert_eq!(stood_still(outcome(Verdict::Failed, "", Some(1)), "a", "a"), outcome(Verdict::Failed, "", Some(1)));
    assert_eq!(
        stood_still(outcome(Verdict::Hung, "the run passed the check's limit", None), "a", "a"),
        outcome(Verdict::Hung, "the run passed the check's limit", None)
    );
}

#[test]
fn a_changed_hash_is_broken_keeping_the_exit_code() {
    assert_eq!(
        stood_still(outcome(Verdict::Proven, "", Some(3)), "a", "b"),
        outcome(Verdict::Broken, "covered code changed during the run", Some(3))
    );
}

#[test]
fn a_changed_hash_replaces_an_earlier_reason() {
    assert_eq!(
        stood_still(outcome(Verdict::Broken, "the run was killed by a signal", None), "a", "b"),
        outcome(Verdict::Broken, "covered code changed during the run", None)
    );
}
