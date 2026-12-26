// codechi:test rit
#![cfg(unix)]
#[path = "python/fake_python.rs"]
mod fake_python;

use cjin_runner::{RunError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};

#[test]
fn a_pytest_run_after_a_stop_and_then_the_bound_is_refused_by_the_stop() {
    fake_python::fake_python(|ctx, cases, launches| {
        cjin_runner::request_stop();
        let bound = Instant::now() + Duration::from_millis(20);
        cjin_runner::bound_invocation(bound);
        while Instant::now() <= bound {
            std::thread::sleep(Duration::from_millis(5));
        }
        let result = Pytest::new(ctx).run_file(&cases);
        assert_eq!(launches(), "", "a program was launched after the stop");
        assert_eq!(result, Err(RunError::Bounded {
            message: cjin_runner::refused_by_stop(&cases[0].id), stop: StopKind::Refused, kept: vec![None, None], fault: None,
        }));
    });
}
