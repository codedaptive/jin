// codechi:test rit
#![cfg(unix)]
#[path = "python/fake_python.rs"]
mod fake_python;

use cjin_runner::{RunError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};

#[test]
fn a_pytest_run_after_the_bound_and_then_a_stop_is_ended_by_the_bound() {
    fake_python::fake_python(|ctx, cases, launches| {
        cjin_runner::bound_invocation(Instant::now());
        cjin_runner::request_stop();
        let result = Pytest::new(ctx).run_file(&cases);
        assert_eq!(launches(), "", "a program was launched after the bound");
        assert_eq!(result, Err(RunError::Bounded {
            message: cjin_runner::stopped_at_bound(&cases[0].id, Duration::ZERO), stop: StopKind::Bound, kept: vec![None, None], fault: None,
        }));
    });
}
