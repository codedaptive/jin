use super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_rows::Reason;
use cjin_runner::{run_reason, RunError, TestRun};
use std::collections::BTreeSet;

pub(crate) fn split(cases: &[&TestCase], mut reports: Reports, code: Option<i32>, run: TestRun, stop: Option<&str>)
    -> Result<Vec<TestRun>, RunError> {
    let invalid = || RunError::unknown(&cases[0].id);
    let asked: Vec<&str> = cases.iter().filter_map(|case| match &case.kind {
        TestKind::Pytest { node } => Some(node.as_str()),
        _ => None,
    }).collect();
    if asked.len() != cases.len() {
        return Err(invalid());
    }
    if let Some(stray) = reports.keys().find(|node| !asked.contains(&node.as_str())) {
        let message = format!("{}: pytest also gave a result for {stray}, which was not asked for, so no result of the run is kept.", cases[0].id);
        return Err(reported(cases, &reports, &run).unwrap_or(RunError::Pending {
            message, fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None,
            reads: run.rows.clone(),
        }));
    }
    if cases.len() == 1 {
        return single(cases[0], reports.remove(asked[0]), code, run).map(|test| vec![test]);
    }
    if let Some(stop) = stop {
        return Err(stopped(cases, &asked, reports, &run, stop));
    }
    if code.is_none() && !matches!(run.reason, Some(Reason::Signal(_))) {
        return Err(stopped(cases, &asked, reports, &run, "jin"));
    }
    if let Some(ended) = unexplained_end(&reports, code, &run) {
        return Err(unexplained(cases, &asked, reports, &run, &ended));
    }
    if reports.len() != cases.len() || !fits(&reports, code) {
        return Err(reported(cases, &reports, &run).unwrap_or_else(invalid));
    }
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let overhead = (run.duration_ms - reports.values().map(|r| r.2).sum::<i64>()).max(0) / cases.len() as i64;
    Ok(asked.iter().filter_map(|node| reports.remove(*node)).map(|(outcome, output, duration, _)| {
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let mut test = TestRun { reason: Some(Reason::Reported), outcome, output, why, duration_ms: overhead + duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        test
    }).collect())
}

fn stopped(cases: &[&TestCase], asked: &[&str], mut reports: Reports, run: &TestRun, stop: &str) -> RunError {
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let kept: Vec<Option<TestRun>> = asked.iter().map(|node| {
        let (outcome, output, duration, _) = reports.remove(*node)?;
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let mut test = TestRun { reason: Some(Reason::Reported), outcome, output, why, duration_ms: duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        Some(test)
    }).collect();
    if stop == "signal" {
        return RunError::Bounded { message: cjin_runner::told_to_stop(&cases[0].id), kept };
    }
    if stop == "bound" {
        let ran = std::time::Duration::from_millis(run.duration_ms.max(0) as u64);
        return RunError::Bounded { message: cjin_runner::stopped_at_bound(&cases[0].id, ran), kept };
    }
    if stop == "sent" {
        return RunError::Bounded { message: run.why.clone(), kept };
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::Partial(kept)
}

fn unexplained_end(reports: &Reports, code: Option<i32>, run: &TestRun) -> Option<String> {
    let failed = reports.values().any(|r| matches!(r.0.as_str(), "fail" | "error"));
    match (code, &run.reason) {
        (Some(0), _) => None,
        (Some(1), _) if failed => None,
        (Some(code), _) => Some(format!("with exit {code},")),
        (None, Some(Reason::Signal(name))) => Some(format!("by {name}, a signal Jin did not send,")),
        (None, _) => None,
    }
}

fn unexplained(cases: &[&TestCase], asked: &[&str], reports: Reports, run: &TestRun, ended: &str) -> RunError {
    let mut error = stopped(cases, asked, reports, run, "unexplained");
    if let RunError::Partial(kept) = &mut error {
        for test in kept.iter_mut().flatten().filter(|test| test.outcome == "pass") {
            test.outcome = "error".into();
            test.reason = Some(Reason::Unclear);
            test.why = format!("pytest reported a pass for it, but its file's run ended {ended} which no test's report explains, so the run proves nothing");
        }
    }
    error
}

fn fits(reports: &Reports, code: Option<i32>) -> bool {
    let failed = reports.values().any(|r| matches!(r.0.as_str(), "fail" | "error"));
    reports.values().all(|r| matches!(r.0.as_str(), "pass" | "skipped" | "error") || r.0 == "fail" && code == Some(1))
        && (code == Some(0) || code == Some(1) && failed)
}

fn single(
    case: &TestCase, own: Option<(String, String, i64, BTreeSet<String>)>, code: Option<i32>, run: TestRun,
) -> Result<TestRun, RunError> {
    let Some((outcome, output, duration, _)) = own else {
        let reason = match run.reason {
            Some(Reason::Limit) => return Ok(run),
            Some(reason @ (Reason::Signal(_) | Reason::Exit(_))) => reason,
            _ => run_reason(false, code, None, false),
        };
        return Err(RunError::no_result(&case.id, reason));
    };
    if run.reason == Some(Reason::Limit) {
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let output = if outcome == "pass" || outcome == "skipped" { run.output.clone() } else { output };
        let mut test = TestRun { reason: Some(Reason::Reported), outcome, output, why, ..run };
        cjin_runner::past_limit(&mut test, duration);
        return Ok(test);
    }
    Ok(match (outcome.as_str(), run.outcome.as_str()) {
        (said, ran) if said == ran => TestRun { reason: Some(Reason::Reported), ..run },
        ("skipped", "pass" | "error") => TestRun { reason: Some(Reason::Reported), outcome, why: String::new(), ..run },
        ("fail", _) => TestRun { reason: Some(Reason::Reported), outcome, output, why: String::new(), ..run },
        ("error", _) => TestRun { reason: Some(Reason::Reported), outcome, why: output.clone(), output, ..run },
        (_, "error") => TestRun { reason: Some(Reason::Unclear), ..run },
        (said, ran) => TestRun {
            reason: Some(Reason::Unclear), outcome: "error".into(),
            why: format!("pytest reported {said} for it, but its summary says {ran}, so the run proves nothing"),
            ..run
        },
    })
}

fn reported(cases: &[&TestCase], reports: &Reports, run: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = cases.iter().map(|case| {
        let TestKind::Pytest { node } = &case.kind else { return None };
        let (outcome, output, duration, _) = reports.get(node).filter(|r| matches!(r.0.as_str(), "fail" | "error"))?;
        let why = if outcome == "error" { output.clone() } else { String::new() };
        Some(TestRun { reason: Some(Reason::Reported), outcome: outcome.clone(), output: output.clone(), why, duration_ms: *duration, input_gap: 0, ..run.clone() })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
