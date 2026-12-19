use crate::End;
use cjin_runner::{past_limit, run_reason, TestRun};

pub(crate) fn result(end: &End, base: &TestRun, overhead: i64) -> TestRun {
    let why = if end.outcome == "skipped" { String::new() } else { end.why.clone() };
    let own_ms = (end.seconds * 1000.0) as i64;
    let mut run = TestRun {
        reason: Some(run_reason(end.reported, None, None, false)),
        outcome: end.outcome.clone(), why, output: end.output.clone(), duration_ms: overhead + own_ms, ..base.clone()
    };
    past_limit(&mut run, own_ms);
    run
}
