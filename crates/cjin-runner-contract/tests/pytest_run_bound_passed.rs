// codechi:test rit
#![cfg(unix)]
#[path = "python/fake_python.rs"]
mod fake_python;

use cjin_runner::{Ending, RunError, Runner, StopKind};
use cjin_runner_pytest::Pytest;
use std::time::Instant;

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
            Err(RunError { ending: Ending::NeverStarted { message, stop: StopKind::Bound }, faults, .. }) if faults.is_empty() => {
                assert_eq!(message, cjin_runner::stop_text(StopKind::Bound, &cases[0].id));
            }
            other => panic!("expected a stop at the bound, got {other:?}"),
        }
    });
}
