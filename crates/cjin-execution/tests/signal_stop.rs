// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::RunError;
use cjin_tracer::Traced;
use std::path::Path;
use tracer_fake::Fake;

#[test]
fn stopped_trace_without_exit_code_is_refused() {
    let top = Path::new(".");
    let tracer = Fake::new([Traced { code: None, over_limit: true, ..Default::default() }]);
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &Evaluator::new(top),
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = Command { program: "python".into(), cases: 1, args: vec![], cwd: top.into(),
        env: vec![], rows: vec![], graph: None, quiet: None, grace: std::time::Duration::ZERO };
    cjin_runner::request_stop();
    let result = execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), &|_| {}, &|_| {});
    match result {
        Err(refused) => match refused.error {
            RunError::Bounded { message, .. } => assert!(cjin_runner::ended_by_stop(&message), "{message}"),
            error => panic!("expected bounded stop, got {error:?}"),
        },
        Ok(run) => panic!("stopped run returned a result: {run:?}"),
    }
}
