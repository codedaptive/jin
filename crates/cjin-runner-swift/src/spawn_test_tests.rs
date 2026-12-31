// codechi:test zit
use super::spawn_test;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{cmd, Allowance, Ending, Permit, RunError, StopKind, Unbounded};
use std::path::Path;
use std::time::{Duration, Instant};

#[test]
fn a_missing_test_program_carries_its_fault_before_and_at_the_bound() {
    let command = cmd("jin-no-such-program-for-tests", &["test"], Path::new("."), &[]);
    let cause = "jin-no-such-program-for-tests: jin-no-such-program-for-tests test: not installed";
    let cases = ["case-a", "case-b"].map(|id| TestCase {
        id: id.into(), runner: "s".into(), kind: TestKind::Swift { node: id.into() },
    });
    let cases = [&cases[0], &cases[1]];
    for at_bound in [false, true] {
        let permit = Allowance::new(&Unbounded, &cjin_runner::ChecksPassed);
        let before = Instant::now();
        let deadline = if at_bound { before } else { before + Duration::from_secs(60) };
        let error = spawn_test(&command, &cases, &permit, Some(deadline)).err();
        let returned = Instant::now();
        let Some(RunError { ending, faults, .. }) = error else { panic!("expected a start fault") };
        let [fault] = faults.as_slice() else { panic!("{faults:?}") };
        let expected = if at_bound {
            Ending::NeverStarted { message: cjin_runner::stop_text(StopKind::Bound, "case-a"), stop: StopKind::Bound }
        } else {
            Ending::Fatal(cause.into())
        };
        assert_eq!(ending, expected);
        assert_eq!(fault.fault.reason, "tool-missing");
        assert_eq!(fault.fault.slower_path, "jin-no-such-program-for-tests installed, then the same command");
        assert_eq!(fault.cause, cause);
        assert!((before..=returned).contains(&fault.met));
        assert_eq!(permit.count(), 0);
    }
}
