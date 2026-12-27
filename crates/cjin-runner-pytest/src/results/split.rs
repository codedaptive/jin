use super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_rows::Reason;
use cjin_runner::{run_reason, Ending, RunError, StopKind, TestRun};
use std::collections::BTreeSet;

pub(crate) fn split(
    cases: &[&TestCase], mut reports: Reports, code: Option<i32>, run: TestRun, stop: Option<StopKind>, ended_early: bool,
) -> Result<Vec<TestRun>, RunError> {
    let invalid = || RunError::unknown(&cases[0].id);
    let asked: Vec<&str> = cases.iter().filter_map(|case| match &case.kind {
        TestKind::Pytest { node } => Some(node.as_str()),
        _ => None,
    }).collect();
    if asked.len() != cases.len() {
        return Err(invalid());
    }
    if let Some(stray) = reports.keys().find(|node| !asked.contains(&node.as_str())) {
        return Err(stray_error(cases, &reports, run, stray));
    }
    if let Some(fault) = run.fault.clone() {
        return Err(RunError::unfinished(fault, kept_reports(&asked, reports, &run)));
    }
    if cases.len() == 1 {
        return single(cases[0], reports.remove(asked[0]), code, run).map(|test| vec![test]);
    }
    if reports.len() != cases.len() || !fits(&reports, code) {
        if stop.is_some() || ended_early {
            return Err(stopped(cases, &asked, reports, &run, stop));
        }
        return Err(reported(cases, &reports, &run).unwrap_or_else(invalid));
    }
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let overhead = (run.duration_ms - reports.values().map(|r| r.2).sum::<i64>()).max(0) / cases.len() as i64;
    Ok(asked.iter().filter_map(|node| reports.remove(*node)).map(|(outcome, output, duration, _)| {
        let why = if outcome == "error" { super::error_why(&output) } else { String::new() };
        let mut test = TestRun { reason: Some(Reason::Reported), outcome, output, why, duration_ms: overhead + duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        test
    }).collect())
}

fn stray_error(cases: &[&TestCase], reports: &Reports, run: TestRun, stray: &str) -> RunError {
    let partial = reported(cases, reports, &run);
    if let Some(fault) = run.fault {
        return RunError::unfinished(fault, match partial {
            Some(RunError { ending: Ending::Partial, kept, .. }) => kept,
            _ => vec![None; cases.len()],
        });
    }
    partial.unwrap_or_else(|| RunError::from(Ending::Pending {
        message: format!("{}: pytest also gave a result for {stray}, which was not asked for, so the run's other results are not kept.", cases[0].id),
        fault: None, tracer_fault: false, tree_changed: false, retry_on_change: None,
        reads: run.rows,
    }))
}

fn kept_reports(asked: &[&str], mut reports: Reports, run: &TestRun) -> Vec<Option<TestRun>> {
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    asked.iter().map(|node| {
        let (outcome, output, duration, _) = reports.remove(*node)?;
        let why = if outcome == "error" { super::error_why(&output) } else { String::new() };
        let mut test = TestRun { reason: Some(Reason::Reported), outcome, output, why, duration_ms: duration, input_gap, fault: None, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        Some(test)
    }).collect()
}

fn stopped(cases: &[&TestCase], asked: &[&str], reports: Reports, run: &TestRun, stop: Option<StopKind>) -> RunError {
    let kept = kept_reports(asked, reports, run);
    if let Some(stop) = stop {
        let ran = std::time::Duration::from_millis(run.duration_ms.max(0) as u64);
        let message = cjin_execution::stop_message(&cases[0].id, ran, stop);
        return RunError::from(Ending::Bounded { stop, message }).with_kept(kept);
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::from(Ending::Partial).with_kept(kept)
}

fn fits(reports: &Reports, code: Option<i32>) -> bool {
    let failed = reports.values().any(|r| matches!(r.0.as_str(), "fail" | "error"));
    reports.values().all(|r| matches!(r.0.as_str(), "pass" | "skipped" | "error") || r.0 == "fail" && code == Some(1))
        && (code == Some(0) || code == Some(1) && failed)
}

fn single(
    case: &TestCase, own: Option<(String, String, i64, BTreeSet<String>)>, code: Option<i32>, run: TestRun,
) -> Result<TestRun, RunError> {
    let Some((outcome, output, _, _)) = own else {
        let reason = match run.reason {
            Some(Reason::Limit) => return Ok(run),
            Some(reason @ (Reason::Signal(_) | Reason::Exit(_))) => reason,
            _ => run_reason(false, code, None, false),
        };
        return Err(RunError::no_result(&case.id, reason, &run.output));
    };
    Ok(match (outcome.as_str(), run.outcome.as_str()) {
        (said, ran) if said == ran => TestRun { reason: Some(Reason::Reported), ..run },
        ("skipped", "pass" | "error") => TestRun { reason: Some(Reason::Reported), outcome, why: String::new(), ..run },
        ("fail", _) => TestRun { reason: Some(Reason::Reported), outcome, output, why: String::new(), ..run },
        ("error", _) => TestRun { reason: Some(Reason::Reported), outcome, why: super::error_why(&output), output, ..run },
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
        let why = if outcome == "error" { super::error_why(output) } else { String::new() };
        Some(TestRun { reason: Some(Reason::Reported), outcome: outcome.clone(), output: output.clone(), why, duration_ms: *duration, input_gap: 0, fault: None, ..run.clone() })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::from(Ending::Partial).with_kept(kept))
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
