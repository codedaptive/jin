// codechi:test rit
#![cfg(unix)]
#[path = "python/fake_python.rs"]
mod fake_python;

use cjin_execution::Execution;
use cjin_runner::{RunError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use cjin_tracer::Traced;
use std::time::{Duration, Instant};

#[test]
fn a_pytest_run_stopped_before_it_starts_is_refused_while_the_bound_is_ahead() {
    fake_python::fake_python(|ctx, cases, launches| {
        cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(40));
        let expected = Err(RunError::Bounded {
            message: cjin_runner::refused_by_stop(&cases[0].id), stop: StopKind::Refused, kept: vec![None, None], fault: None,
        });
        let tracer = tracer_fake::Fake::new([Traced { told: true, refused: true, ..Default::default() }]);
        let at_spawn = Pytest::new(Execution { tracer: &tracer, ..ctx }).run_file(&cases);
        assert_eq!(at_spawn, expected, "the tracer refused the start");
        cjin_runner::request_stop();
        let before = Pytest::new(ctx).run_file(&cases);
        assert_eq!(before, expected, "the stop came before the launch");
        assert_eq!(launches(), "", "a program was launched after the stop");
    });
}
