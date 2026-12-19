use super::{End, RunError, TestRun};
use cjin_runner::{past_limit, run_reason};

pub(crate) fn test_ended(line: &str) -> bool {
    let line = line.trim();
    if line.starts_with("Test Case '") {
        return [" passed (", " failed (", " skipped"].iter().any(|said| line.contains(said));
    }
    line.contains("Test ") && [" passed after ", " failed after ", " skipped"].iter().any(|said| line.contains(said))
}

pub(crate) fn finished(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Vec<Option<TestRun>> {
    ids.iter().map(|id| ended.get(id).map(|end| result(end, base, 0))).collect()
}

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

pub(crate) fn reported(ids: &[String], ended: &std::collections::BTreeMap<String, End>, base: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = ids.iter().map(|id| {
        let end = ended.get(id).filter(|end| end.outcome != "pass" && end.outcome != "skipped")?;
        Some(result(end, base, 0))
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}

pub(crate) fn tool_fault(e: String) -> RunError {
    RunError::from(
        if e.starts_with("1:") || e.starts_with("4:") || cjin_runner::at_bound(&e) || cjin_runner::ended_by_stop(&e) { e } else { format!("4:{e}") },
    )
}

pub(crate) fn exit_signal(status: &std::process::ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    { std::os::unix::process::ExitStatusExt::signal(status) }
    #[cfg(not(unix))]
    { None }
}
