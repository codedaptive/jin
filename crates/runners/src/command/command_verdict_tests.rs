use super::command_verdict;
use crate::Verdict;

#[test]
fn exit_zero_is_proven() {
    assert_eq!(command_verdict(Some(0), "all good\n", &[]), Verdict::Proven);
}

#[test]
fn a_non_zero_exit_is_failed() {
    assert_eq!(command_verdict(Some(1), "error[E0308]: mismatched types\n", &[]), Verdict::Failed);
    assert_eq!(command_verdict(Some(101), "", &[]), Verdict::Failed);
    assert_eq!(command_verdict(Some(-1), "", &[]), Verdict::Failed);
}

#[test]
fn a_run_killed_by_a_signal_is_broken() {
    assert_eq!(
        command_verdict(None, "partial output\n", &[]),
        Verdict::Broken { reason: "the run was killed by a signal".to_string() }
    );
}

#[test]
fn a_broken_when_phrase_is_broken_even_on_exit_zero() {
    let broken_when = vec!["could not reach the registry".to_string()];
    assert_eq!(
        command_verdict(Some(0), "step 1 done\n  warning: could not reach the registry\n", &broken_when),
        Verdict::Broken { reason: "warning: could not reach the registry".to_string() }
    );
}

#[test]
fn a_broken_when_phrase_outranks_a_failure_and_a_signal() {
    let broken_when = vec!["out of memory".to_string()];
    let expected = Verdict::Broken { reason: "fatal: Out of memory".to_string() };
    assert_eq!(command_verdict(Some(2), "fatal: Out of memory\n", &broken_when), expected);
    assert_eq!(command_verdict(None, "fatal: Out of memory\n", &broken_when), expected);
}

#[test]
fn the_runners_own_phrases_do_not_apply_to_a_command() {
    assert_eq!(command_verdict(Some(0), "No space left on device\n", &[]), Verdict::Proven);
}
