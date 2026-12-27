// codechi:test zit
use super::spawn_test;
use cjin_runner::{cmd, Ending, RunError, StopKind};
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn a_missing_test_program_carries_a_fault_only_at_the_bound() {
    let command = cmd("jin-no-such-program-for-tests", &["test"], Path::new("."), &[]);
    let cause = "jin-no-such-program-for-tests: jin-no-such-program-for-tests test: not installed";
    let ahead = Instant::now() + Duration::from_secs(60);
    assert_eq!(spawn_test(&command, "case-a", 2, Some(ahead)).err(), Some(RunError::from(Ending::Fatal(format!(
        "4:{cause}\ntool fault: tool-missing; slower path: jin-no-such-program-for-tests installed, then the same command"
    )))));

    let bound = Instant::now();
    let error = spawn_test(&command, "case-a", 2, Some(bound)).err();
    let returned = Instant::now();
    let Some(RunError { ending: Ending::NeverStarted { message, stop: StopKind::Bound }, faults, .. }) = error else { panic!("{error:?}") };
    let [fault] = faults.as_slice() else { panic!("{faults:?}") };
    assert_eq!(message, cjin_runner::stop_text(StopKind::Bound, "case-a"));
    assert_eq!(fault.fault.reason, "tool-missing");
    assert_eq!(fault.cause, cause);
    assert!((bound..=returned).contains(&fault.met));
}
