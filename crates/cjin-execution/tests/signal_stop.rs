// codechi:test zit
#[path = "session/told_during.rs"]
mod told_during;

use cjin_cases::{TestCase, TestKind};
use cjin_evaluator::Evaluator;
use cjin_execution::{begin, execute, Command, Execution, Stop};
use cjin_runner::{Ending, RunError, StopKind};
use cjin_tracer::Traced;
use std::path::Path;
use std::time::{Duration, Instant};
use told_during::ToldDuring;
use tracer_fake::Fake;

#[test]
fn stopped_trace_is_returned_only_for_multiple_cases() {
    let top = Path::new(".");
    cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(20));
    let rows = [
        (1, false, false, true, StopKind::Bound),
        (2, false, false, true, StopKind::Bound),
        (1, true, true, false, StopKind::Refused),
        (2, true, true, false, StopKind::Refused),
        (2, true, false, false, StopKind::Ended),
    ];
    let tracer = ToldDuring { reports: Fake::new(rows.map(|(_, told, refused, over_limit, _)| Traced {
        code: None, told, refused, over_limit, ..Default::default()
    })), until: None };
    let ctx = Execution {
        config: &Default::default(), tracer: &tracer, evaluator: &Evaluator::new(top).set_up().unwrap(),
        state: top, tools: None, events: Some(&|_| Default::default()), tracked: &Default::default(),
        permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
    };
    let case = TestCase { id: "p:test".into(), runner: "p".into(), kind: TestKind::Pytest { node: "test".into() } };
    let command = |cases| Command { program: "python".into(), tool_run: true, cases, file: case.file(), args: vec![], cwd: top.into(),
        ids: ["p:test", "p:other"].into_iter().take(cases).map(String::from).collect(),
        env: vec![], rows: vec![], graph: None, quiet: None, grace: Duration::ZERO,
        untracked: vec![], rewrites: None };
    for (cases, _, was_refused, _, expected) in rows {
        let mut cut = None;
        let result = execute(&ctx, &case, begin(&ctx), command(cases), |trace| {
            cut = trace.stop;
            Ok(())
        }, &|_| {}, &|_| {}, &|_| {}).map(|run| run.outcome).map_err(|refused| refused.error);
        match (was_refused, cases) {
            (true, _) => assert!(matches!(&result, Err(RunError { ending: Ending::NeverStarted { stop, .. }, faults, .. }) if faults.is_empty() && *stop == expected),
                "{cases} cases, refused: {result:?}"),
            (false, 1) => assert!(matches!(&result, Err(RunError { ending: Ending::Bounded { stop, .. }, faults, .. }) if faults.is_empty() && *stop == expected),
                "1 case, cut: {result:?}"),
            (false, _) => {
                assert_eq!(result, Ok("error".to_owned()), "{cases} cases, cut by {expected:?}");
                assert_eq!(cut, Some(Stop::Cut(expected)));
            }
        }
    }
    for cases in [1, 2] {
        let refused = execute(&ctx, &case, begin(&ctx), command(cases), |_| Ok(()), &|_| {}, &|_| {}, &|_| {})
            .map_err(|refused| refused.error);
        assert_eq!(refused, Err(RunError::from(Ending::NeverStarted {
            message: cjin_runner::refused_by_stop("p:test"), stop: StopKind::Refused,
        })));
    }
    assert_eq!(tracer.reports.calls.lock().unwrap().len(), rows.len(), "a program was launched after the stop");
}
