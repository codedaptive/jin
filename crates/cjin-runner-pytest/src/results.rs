//! Match the report to the requested node ids before sharing the file trace.
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{RunError, TestRun};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type Reports = BTreeMap<String, (String, String, i64, BTreeSet<String>)>;

/// A process exit or a report missing a node cannot stand for a completed file.
pub(super) fn split(cases: &[&TestCase], mut reports: Reports, code: Option<i32>, run: TestRun)
    -> Result<Vec<TestRun>, RunError> {
    if cases.len() == 1 { return Ok(vec![run]); }
    let invalid = || RunError::unknown(&cases[0].id);
    let failed = reports.values().any(|r| r.0 != "pass");
    if reports.len() != cases.len() || !(code == Some(0) || code == Some(1) && failed) {
        return Err(invalid());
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
