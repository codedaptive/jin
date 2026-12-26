// codechi:test rit
#![cfg(unix)]
#[path = "python/fake_python.rs"]
mod fake_python;

use cjin_runner::{RunError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use std::time::{Duration, Instant};

#[test]
fn a_pytest_run_after_the_bound_has_passed_launches_nothing() {
    fake_python::fake_python(|ctx, cases, launches| {
        let pytest = Pytest::new(ctx);
        let unbounded = pytest.run_file(&cases);
        assert_eq!(launches(), "launched\n", "{unbounded:?}");
        cjin_runner::bound_invocation(Instant::now());
        let bounded = pytest.run_file(&cases);
        assert_eq!(launches(), "launched\n", "a program was launched after the bound");
        match bounded {
            Err(RunError::Bounded { message, stop: StopKind::Bound, kept, .. }) => {
                assert_eq!(message, cjin_runner::stopped_at_bound(&cases[0].id, Duration::ZERO));
                assert_eq!(kept, [None, None]);
            }
            other => panic!("expected a stop at the bound, got {other:?}"),
        }
    });
}
