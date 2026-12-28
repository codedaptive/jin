// codechi:test zit
use cjin_runner::{RunFault, StopKind};
use std::time::Instant;

#[test]
fn a_git_call_after_the_bound_and_then_a_stop_is_stopped_by_the_bound() {
    let dir = tempfile::tempdir().unwrap();
    cjin_runner::bound_invocation(Instant::now());
    cjin_runner::request_stop();
    let error = cjin_runner::git_call_met(dir.path(), &["status"], None).unwrap_err();
    assert_eq!(error, cjin_runner::StepFault::Run(RunFault::Stopped(StopKind::Bound,
        "git status was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.".into())));
}
