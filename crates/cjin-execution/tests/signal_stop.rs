// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution};
use cjin_runner::RunError;
use cjin_tracer::Traced;
use std::path::Path;
use tracer_fake::Fake;

#[test]
fn stopped_trace_is_returned_only_for_multiple_cases() {
    let top = Path::new(".");
    let counts = [1, 2];
    let tracer = Fake::new(counts.map(|_| Traced { code: None, told: true, ..Default::default() }));
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &Evaluator::new(top).set_up().unwrap(),
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    for cases in counts {
        let command = Command { program: "python".into(), tool_run: true, cases, args: vec![], cwd: top.into(),
            ids: ["p:test", "p:other"].into_iter().take(cases).map(String::from).collect(),
            env: vec![], rows: vec![], graph: None, quiet: None, grace: std::time::Duration::ZERO,
            untracked: vec![], rewrites: None };
        match execute(&ctx, &case, begin(&ctx), command, |_| Ok(()), &|_| {}, &|_| {}, &|_| {}) {
            Err(refused) => {
                assert_eq!(cases, 1);
                let RunError::Bounded { message, .. } = refused.error else { panic!("expected bounded stop") };
                assert!(cjin_runner::ended_by_stop(&message), "{message}");
            }
            Ok(run) => {
                assert_eq!(cases, 2);
                assert_eq!(run.outcome, "error");
                assert!(cjin_runner::ended_by_stop(&run.why), "{}", run.why);
            }
        }
    }
}
