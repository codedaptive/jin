//! Match the report to the requested node ids before sharing the file trace.
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{RunError, TestRun};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Reports = BTreeMap<String, (String, String, i64, BTreeSet<String>)>;

/// A process exit or a report missing a node cannot stand for a completed file: each failure or error pytest reported
/// is kept, and the other tests run again alone (ruling 73). A run of one test gives that test's own report, never
/// another id's or the summary's count: a report for an id not asked for keeps no result but the asked test's failure.
pub(super) fn split(cases: &[&TestCase], mut reports: Reports, code: Option<i32>, run: TestRun, stop: Option<&str>)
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
        }));
    }
    if cases.len() == 1 {
        return single(cases[0], reports.remove(asked[0]), run).map(|test| vec![test]);
    }
    if let Some(stop) = stop {
        return Err(stopped(cases, &asked, reports, &run, stop));
    }
    let failed = reports.values().any(|r| r.0 != "pass");
    let fits = reports.values().all(|r| matches!(r.0.as_str(), "pass" | "error") || r.0 == "fail" && code == Some(1));
    if reports.len() != cases.len() || !fits || !(code == Some(0) || code == Some(1) && failed) {
        return Err(reported(cases, &reports, &run).unwrap_or_else(invalid));
    }
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let overhead = (run.duration_ms - reports.values().map(|r| r.2).sum::<i64>()).max(0) / cases.len() as i64;
    Ok(asked.iter().filter_map(|node| reports.remove(*node)).map(|(outcome, output, duration, _)| {
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let mut test = TestRun { outcome, output, why, duration_ms: overhead + duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        test
    }).collect())
}

/// What a run of several of `cases` (nodes `asked`) that ended itself (`stop.py`) keeps: each test pytest reported
/// ending, the bound (`stop` is `bound`) leaving the rest to the next call, and a test past its own limit (`slow`) its
/// error, the rest then run again alone (rulings 88 and 91).
fn stopped(cases: &[&TestCase], asked: &[&str], mut reports: Reports, run: &TestRun, stop: &str) -> RunError {
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let kept: Vec<Option<TestRun>> = asked.iter().map(|node| {
        let (outcome, output, duration, _) = reports.remove(*node)?;
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let mut test = TestRun { outcome, output, why, duration_ms: duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        Some(test)
    }).collect();
    if stop == "bound" {
        let ran = std::time::Duration::from_millis(run.duration_ms.max(0) as u64);
        return RunError::Bounded { message: cjin_runner::stopped_at_bound(&cases[0].id, ran), kept };
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::Partial(kept)
}

/// The result of a run of `case` alone, from pytest's own report of it (`own`) and the run: the run where they agree;
/// a failure or an error the report gives where the run says otherwise (a later stop never takes it, ruling 73); the
/// run's error where the report has the test pass; and with no report of it, the run only when the run itself is an
/// error (it was stopped), never a pass or a failure counted from the summary.
fn single(case: &TestCase, own: Option<(String, String, i64, BTreeSet<String>)>, run: TestRun) -> Result<TestRun, RunError> {
    let Some((outcome, output, _, _)) = own else {
        return if run.outcome == "error" { Ok(run) } else { Err(RunError::unknown(&case.id)) };
    };
    Ok(match (outcome.as_str(), run.outcome.as_str()) {
        (said, ran) if said == ran => run,
        ("fail", _) => TestRun { outcome, output, why: String::new(), ..run },
        ("error", _) => TestRun { outcome, why: output.clone(), output, ..run },
        (_, "error") => run,
        (said, ran) => TestRun {
            outcome: "error".into(),
            why: format!("pytest reported {said} for it, but its summary says {ran}, so the run proves nothing"),
            ..run
        },
    })
}

/// The failures and errors pytest reported for `cases` in a run that did not complete, each in its place, as a partial
/// result; None when it reported none.
fn reported(cases: &[&TestCase], reports: &Reports, run: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = cases.iter().map(|case| {
        let TestKind::Pytest { node } = &case.kind else { return None };
        let (outcome, output, duration, _) = reports.get(node).filter(|r| matches!(r.0.as_str(), "fail" | "error"))?;
        let why = if outcome == "error" { output.clone() } else { String::new() };
        Some(TestRun { outcome: outcome.clone(), output: output.clone(), why, duration_ms: *duration, input_gap: 0, ..run.clone() })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}

/// The failures and errors pytest reported as each happened (`<scans>.failed`, one JSON line each), by node: what a run
/// that ended before writing its scans still says for certain. Only a test's call is reported failed, so a node with
/// a failed call is a failure though its setup or teardown also gave an error.
pub(super) fn read_failed(path: &std::path::Path) -> Reports {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Reports::new();
    for line in text.lines() {
        if let Ok((node, outcome, output, ms)) = serde_json::from_str::<(String, String, String, i64)>(line) {
            let entry = out.entry(node).or_insert_with(|| (outcome.clone(), String::new(), 0, BTreeSet::new()));
            if outcome == "fail" {
                entry.0 = outcome;
            }
            entry.1 = [entry.1.as_str(), output.as_str()].iter().filter(|t| !t.is_empty()).copied().collect::<Vec<_>>().join("\n");
            entry.2 += ms;
        }
    }
    out
}

/// The failures of `early` for `cases`, each in its place, as a partial result of a run that left nothing else to read
/// (no file read is known for them); None when there is none.
pub(super) fn early(cases: &[&TestCase], early: &Reports) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = cases.iter().map(|case| {
        let TestKind::Pytest { node } = &case.kind else { return None };
        let (outcome, output, duration, _) = early.get(node)?;
        let why = if outcome == "error" { output.clone() } else { String::new() };
        Some(TestRun { leftovers: Vec::new(), input_gap: 0, outcome: outcome.clone(), why, output: output.clone(), duration_ms: *duration,
            rows: Vec::new(), group: None })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::Partial(kept))
}

/// The failures of `early` for `cases` from `run`, a run whose scans were incomplete (`error`), as a partial result:
/// each kept with what the tracer saw the run read, and saying that pytest's own records of its inputs (its import
/// probes among them) are missing from it; the other tests run again alone. A test run alone keeps the run's time.
/// None when there is none.
pub(super) fn unscanned(cases: &[&TestCase], early: &Reports, run: &TestRun, error: &str) -> Option<RunError> {
    let RunError::Partial(kept) = self::early(cases, early)? else { return None };
    let note = format!("\n\nJin: {error}, so this result keeps only the inputs the tracer saw, without pytest's own records of them.");
    Some(RunError::Partial(kept.into_iter().map(|kept| kept.map(|test| TestRun {
        why: if test.why.is_empty() { test.why } else { format!("{}{note}", test.why) },
        output: format!("{}{note}", test.output),
        duration_ms: if cases.len() == 1 { run.duration_ms } else { test.duration_ms },
        rows: run.rows.clone(),
        group: run.group.clone(),
        leftovers: run.leftovers.clone(),
        ..test
    })).collect()))
}
