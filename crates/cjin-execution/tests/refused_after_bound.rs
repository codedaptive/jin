// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::{Ending, RunError, StopKind};
use cjin_tracer::{Traced, Tracer};
use std::ffi::OsStr;
use std::path::Path;
use std::time::{Duration, Instant};
use tracer_fake::Fake;

struct RefusedAfterBound(Fake);

impl Tracer for RefusedAfterBound {
    fn trace(
        &self, program: &OsStr, args: &[String], cwd: &Path, keep: &[String], env: &[(String, String)],
        limit: Duration, tools: Option<&Path>,
    ) -> Traced {
        cjin_runner::bound_invocation(Instant::now());
        cjin_runner::request_stop();
        self.0.trace(program, args, cwd, keep, env, limit, tools)
    }
}

#[test]
fn a_launch_the_tracer_refused_after_the_bound_passed_is_stopped_by_the_bound() {
    let top = Path::new(".");
    let evaluator = Evaluator::new(top).set_up().unwrap();
    let tracer = RefusedAfterBound(Fake::new([Traced { code: None, told: true, refused: true, ..Default::default() }]));
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &evaluator,
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(), permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command { program: "python".into(), tool_run: true, cases: 1, file: case.file(), args: vec![], cwd: top.into(),
        ids: vec![case.id.clone()],
        env: vec![], rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        untracked: vec![], rewrites: None };
    let error = execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {})
        .map_err(|refused| refused.error).unwrap_err();
    assert!(matches!(&error, RunError { ending: Ending::NeverStarted { stop: StopKind::Bound, .. }, faults, .. } if faults.is_empty()), "{error:?}");
    let Ending::NeverStarted { message, stop } = error.ending else { unreachable!() };
    assert_eq!(stop, StopKind::Bound, "{message}");
    assert!(message.starts_with("p:test ") && message.contains(cjin_runner::BOUND_STOP), "{message}");
    assert_eq!(tracer.0.calls.lock().unwrap().len(), 1);
}
