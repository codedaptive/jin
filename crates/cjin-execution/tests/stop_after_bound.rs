// codechi:test zit
#[path = "session/told_during.rs"]
mod told_during;

use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution, Stop};
use cjin_runner::StopKind;
use cjin_tracer::Traced;
use std::path::Path;
use std::time::{Duration, Instant};
use told_during::ToldDuring;
use tracer_fake::Fake;

#[test]
fn a_stop_told_after_the_bound_passed_leaves_the_run_ended_by_the_bound() {
    let top = Path::new(".");
    let evaluator = Evaluator::new(top).set_up().unwrap();
    let bound = Instant::now() + Duration::from_secs(2);
    let tracer = ToldDuring {
        reports: Fake::new([Traced { code: None, told: true, ..Default::default() }]), until: Some(bound),
    };
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &evaluator,
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(), permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command { program: "python".into(), tool_run: true, cases: 2, file: case.file(), args: vec![], cwd: top.into(),
        ids: vec!["p:test".into(), "p:other".into()],
        env: vec![], rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        untracked: vec![], rewrites: None };
    cjin_runner::bound_invocation(bound);
    let mut seen = None;
    let run = execute(&ctx, &case, begin(&ctx), command, |trace| {
        seen = Some((trace.stop, trace.ended));
        Ok(())
    }, &|_| {}, &|_| {}, &|_| {}).map_err(|refused| refused.error).unwrap();
    assert_eq!(seen, Some((Some(Stop::Cut(StopKind::Bound)), Some(StopKind::Bound))));
    assert!(run.why.starts_with("p:test ") && run.why.contains(cjin_runner::BOUND_STOP), "{}", run.why);
}
