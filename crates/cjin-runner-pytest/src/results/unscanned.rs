use super::Reports;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{RunError, TestRun};

pub(crate) fn unscanned(cases: &[&TestCase], early: &Reports, run: &TestRun, error: &str, stop: Option<&str>) -> Option<RunError> {
    let RunError::Partial(kept) = super::early(cases, early)? else { return None };
    let note = format!("\n\nJin: {error}, so this result keeps only the inputs the tracer saw, without pytest's own records of them.");
    Some(RunError::Partial(kept.into_iter().zip(cases).map(|(slot, case)| {
        let TestKind::Pytest { node } = &case.kind else { return None };
        let mut test = super::slow_row(slot?, node, stop);
        test.output.push_str(&note);
        Some(TestRun {
            duration_ms: if cases.len() == 1 { run.duration_ms } else { test.duration_ms },
            rows: run.rows.clone(),
            group: run.group.clone(),
            leftovers: run.leftovers.clone(),
            ..test
        })
    }).collect()))
}

#[cfg(test)]
#[path = "unscanned_tests.rs"]
mod tests;
