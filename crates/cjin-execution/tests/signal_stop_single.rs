// codechi:test zit
#[path = "session/told_during.rs"]
mod told_during;

use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::{Ending, RunError, StopKind};
use cjin_tracer::Traced;
use std::path::Path;
use std::time::{Duration, Instant};
use told_during::ToldDuring;
use tracer_fake::Fake;

#[test]
fn a_stop_told_during_a_single_case_ends_it() {
    let top = Path::new(".");
    let evaluator = Evaluator::new(top).set_up().unwrap();
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(20));
    let tracer = ToldDuring {
        reports: Fake::new([Traced { code: None, told: true, ..Default::default() }]), until: None,
    };
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &evaluator,
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(), permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command { program: "python".into(), tool_run: true, cases: 1, file: case.file(), args: vec![], cwd: top.into(),
        ids: vec![case.id.clone()],
        env: vec![], rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        untracked: vec![], rewrites: None };
    let result = execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {})
        .map_err(|refused| refused.error);
    assert_eq!(result, Err(RunError::from(Ending::Bounded {
        message: cjin_runner::told_to_stop("p:test"), stop: StopKind::Ended,
    }).with_kept(vec![None])));
    assert_eq!(tracer.reports.calls.lock().unwrap().len(), 1);
}
