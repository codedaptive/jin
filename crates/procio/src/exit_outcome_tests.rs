use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::stop_cause::StopCause;

#[test]
fn a_stop_decides_whatever_the_status() {
    assert_eq!(exit_outcome(Some(0), None, Some(StopCause::Told)), Outcome::Told);
    assert_eq!(exit_outcome(None, Some(9), Some(StopCause::Told)), Outcome::Told);
    assert_eq!(exit_outcome(None, Some(15), Some(StopCause::Hung)), Outcome::Hung);
    assert_eq!(exit_outcome(Some(0), None, Some(StopCause::Hung)), Outcome::Hung);
    assert_eq!(exit_outcome(None, Some(9), Some(StopCause::OverLimit)), Outcome::OverLimit);
    assert_eq!(exit_outcome(Some(1), None, Some(StopCause::OverLimit)), Outcome::OverLimit);
}

#[test]
fn an_exit_code_is_exited() {
    assert_eq!(exit_outcome(Some(3), None, None), Outcome::Exited { code: 3 });
    assert_eq!(exit_outcome(Some(15), None, None), Outcome::Exited { code: 15 });
}

#[test]
fn a_signal_jin_did_not_send_is_killed_by_other() {
    assert_eq!(exit_outcome(None, Some(15), None), Outcome::KilledByOther { signal: 15 });
}

#[test]
fn neither_code_nor_signal_could_not_start() {
    assert_eq!(
        exit_outcome(None, None, None),
        Outcome::CouldNotStart { reason: "the program ended with neither an exit code nor a signal".to_owned() }
    );
}
