//! Match the report to the requested node ids before sharing the file trace.
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{RunError, TestRun};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Reports = BTreeMap<String, (String, String, i64, BTreeSet<String>)>;

/// A process exit or a report missing a node cannot stand for a completed file: each failure or error pytest reported
/// is kept, and the other tests run again alone (ruling 73).
pub(super) fn split(cases: &[&TestCase], mut reports: Reports, code: Option<i32>, run: TestRun)
    -> Result<Vec<TestRun>, RunError> {
    if cases.len() == 1 {
        let TestKind::Pytest { node } = &cases[0].kind else { return Ok(vec![run]) };
        return Ok(vec![match reports.remove(node).filter(|r| r.0 == "fail" && run.outcome == "error") {
            Some((outcome, output, _, _)) => TestRun { outcome, output, why: String::new(), ..run },
            None => run,
        }]);
    }
    let invalid = || RunError::unknown(&cases[0].id);
    let failed = reports.values().any(|r| r.0 != "pass");
    if reports.len() != cases.len() || !(code == Some(0) || code == Some(1) && failed) {
        return Err(reported(cases, &reports, &run).unwrap_or_else(invalid));
    }
    let input_gap = run.gap(reports.values_mut().map(|r| &mut r.3));
    let overhead = (run.duration_ms - reports.values().map(|r| r.2).sum::<i64>()).max(0) / cases.len() as i64;
    cases.iter().map(|case| {
        let TestKind::Pytest { node } = &case.kind else { return Err(invalid()) };
        let (outcome, output, duration, _) = reports.remove(node).ok_or_else(invalid)?;
        if !matches!(outcome.as_str(), "pass" | "fail" | "error") || outcome == "fail" && code != Some(1) {
            return Err(invalid());
        }
        let why = if outcome == "error" { output.clone() } else { String::new() };
        let mut test = TestRun { outcome, output, why, duration_ms: overhead + duration, input_gap, ..run.clone() };
        cjin_runner::past_limit(&mut test, duration);
        Ok(test)
    }).collect()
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
/// that ended before writing its scans still says for certain.
pub(super) fn read_failed(path: &std::path::Path) -> Reports {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Reports::new();
    for line in text.lines() {
        if let Ok((node, outcome, output, ms)) = serde_json::from_str::<(String, String, String, i64)>(line) {
            let entry = out.entry(node).or_insert_with(|| (outcome.clone(), String::new(), 0, BTreeSet::new()));
            if outcome == "error" {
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
