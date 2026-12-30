use super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_rows::Reason;
use cjin_runner::{Ending, RunError, TestRun};

pub(crate) fn early(cases: &[&TestCase], early: &Reports, launched: &TestRun) -> Option<RunError> {
    let kept: Vec<Option<TestRun>> = cases.iter().map(|case| {
        let TestKind::Pytest { node } = &case.kind else { return None };
        let (outcome, output, duration, _) = early.get(node)?;
        let why = if outcome == "error" { super::error_why(output) } else { String::new() };
        Some(TestRun {
            build_records: Default::default(),
            leftovers: Vec::new(), reason: Some(Reason::Reported), input_gap: 0, outcome: outcome.clone(), why, output: output.clone(),
            duration_ms: Some(*duration), file_duration_ms: None, rows: Vec::new(), group: None, untracked: Vec::new(), fault: None,
            started: launched.started, started_monotonic: launched.started_monotonic, ended_at: launched.ended_at,
            ended_monotonic: launched.ended_monotonic, evidence: launched.evidence.clone(),
        })
    }).collect();
    kept.iter().any(Option::is_some).then_some(RunError::from(Ending::Partial).with_kept(kept))
}

#[cfg(test)]
#[path = "early_tests.rs"]
mod tests;
