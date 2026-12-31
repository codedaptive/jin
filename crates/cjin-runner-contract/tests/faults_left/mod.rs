use cjin_runner::Runner;
use std::time::Instant;

pub fn check(runner: &dyn Runner, expected: Option<(&str, Instant, Instant)>) {
    let faults = runner.faults_left();
    match expected {
        Some((reason, bound, returned)) => {
            assert_eq!(faults.len(), 1, "{faults:?}");
            assert_eq!(faults[0].fault.reason, reason);
            assert!((bound..=returned).contains(&faults[0].met), "{faults:?}");
        }
        None => assert!(faults.is_empty(), "{faults:?}"),
    }
    assert!(runner.faults_left().is_empty());
}
