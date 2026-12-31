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
        return Err(stray_error(cases, &asked, &reports, run, stray));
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
        return Err(reported(&asked, &reports, &run).unwrap_or_else(invalid));
    }
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let file_duration_ms = own_time(&asked, &reports, run.duration_ms);
    Ok(asked.iter().filter_map(|node| reports.remove(*node)).map(|(outcome, output, duration, _)| {
        let why = if outcome == "error" { super::error_why(&output) } else { String::new() };
        let mut test = TestRun {
            reason: Some(Reason::Reported), outcome, output, why, duration_ms: Some(duration),
            file_duration_ms, input_gap, ..run.clone()
        };
        cjin_runner::past_limit(&mut test, duration);
        test
    }).collect())
}

fn own_time(asked: &[&str], reports: &Reports, wall: Option<i64>) -> Option<i64> {
    cjin_runner::unowned_ms(wall, asked.iter().map(|node| reports.get(*node).map(|r| r.2)))
}

fn stray_error(cases: &[&TestCase], asked: &[&str], reports: &Reports, run: TestRun, stray: &str) -> RunError {
    let partial = reported(asked, reports, &run);
    if let Some(fault) = run.fault {
        return RunError::unfinished(fault, match partial {
            Some(RunError { ending: Ending::Partial, kept, .. }) => kept,
            _ => vec![None; cases.len()],
        });
    }
    partial.unwrap_or_else(|| RunError::from(Ending::Pending {
        message: format!("{}: pytest also gave a result for {stray}, which was not asked for, so the run's other results are not kept.", cases[0].id),
        fault: None, tracer_fault: false, unkept: None, retry_on_change: None,
        reads: run.rows,
    }))
}

fn kept_reports(asked: &[&str], mut reports: Reports, run: &TestRun) -> Vec<Option<TestRun>> {
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let file_duration_ms = own_time(asked, &reports, run.duration_ms);
    asked.iter().map(|node| {
        let (outcome, output, duration, _) = reports.remove(*node)?;
        let why = if outcome == "error" { super::error_why(&output) } else { String::new() };
        let mut test = TestRun {
            reason: Some(Reason::Reported), outcome, output, why, duration_ms: Some(duration),
            file_duration_ms, input_gap, fault: None, ..run.clone()
        };
        cjin_runner::past_limit(&mut test, duration);
        Some(test)
    }).collect()
}

fn stopped(cases: &[&TestCase], asked: &[&str], reports: Reports, run: &TestRun, stop: Option<StopKind>) -> RunError {
    let kept = kept_reports(asked, reports, run);
    if let Some(stop) = stop {
        let id = &cases[0].id;
        let message = run.duration_ms.and_then(|ms| u64::try_from(ms).ok()).map_or_else(
            || cjin_runner::stop_text(stop, id),
            |ms| cjin_execution::stop_message(id, std::time::Duration::from_millis(ms), stop),
        );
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
    let Some((outcome, output, duration, _)) = own else {
        let reason = match run.reason {
            Some(Reason::Limit) => return Ok(TestRun { duration_ms: None, file_duration_ms: run.duration_ms, ..run }),
            Some(reason @ (Reason::Signal(_) | Reason::Exit(_))) => reason,
            _ => run_reason(false, code, None, false),
        };
        return Err(RunError::no_result(&case.id, reason, &run.output));
    };
    let file_duration_ms = cjin_runner::unowned_ms(run.duration_ms, [Some(duration)]);
    let run = TestRun { duration_ms: Some(duration), file_duration_ms, ..run };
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

fn reported(asked: &[&str], reports: &Reports, run: &TestRun) -> Option<RunError> {
    let file_duration_ms = own_time(asked, reports, run.duration_ms);
    let kept: Vec<Option<TestRun>> = asked.iter().map(|node| {
        let (outcome, output, duration, _) = reports.get(*node).filter(|r| matches!(r.0.as_str(), "fail" | "error"))?;
        let why = if outcome == "error" { super::error_why(output) } else { String::new() };
        Some(TestRun {
            reason: Some(Reason::Reported), outcome: outcome.clone(), output: output.clone(), why,
            duration_ms: Some(*duration), file_duration_ms, input_gap: 0, fault: None, ..run.clone()
        })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::from(Ending::Partial).with_kept(kept))
}

#[cfg(test)]
#[path = "split_tests.rs"]
mod tests;
